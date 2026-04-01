/**
 * End-to-end integration test across Search, ResourceManager, Crafting, and Marketplace: register a player,
 * search for resources (with cooldown tolerance), mint extra resources for a recipe, craft Elder's Staff (item 1),
 * then sell it for MagicToken and assert balances.
 */
import * as anchor from "@coral-xyz/anchor";
import { Program, BN } from "@coral-xyz/anchor";
import { Keypair, PublicKey, SystemProgram, LAMPORTS_PER_SOL, Transaction, sendAndConfirmTransaction } from "@solana/web3.js";
import { TOKEN_2022_PROGRAM_ID, TOKEN_PROGRAM_ID, getAssociatedTokenAddressSync, getAccount as getTokenAccount, createInitializeMintInstruction, createAssociatedTokenAccountInstruction, getMintLen } from "@solana/spl-token";
import { assert } from "chai";
import { ResourceManager } from "../../../target/types/resource_manager";
import { MagicToken } from "../../../target/types/magic_token";
import { ItemNft } from "../../../target/types/item_nft";
import { Search } from "../../../target/types/search";
import { Crafting } from "../../../target/types/crafting";
import { Marketplace } from "../../../target/types/marketplace";
import { state } from "../../shared_state";
import { getOrCreateKeypair, safeAirdrop } from "../../helpers/keypair";

const TOKEN_METADATA_PROGRAM_ID = new PublicKey("metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s");

/**
 * Allocates and initializes a legacy SPL mint (0 decimals); `authority` is typically the item mint authority PDA.
 */
async function createStandardMint(provider: anchor.AnchorProvider, kp: Keypair, authority: PublicKey): Promise<void> {
  const admin = provider.wallet as anchor.Wallet;
  const mintLen = getMintLen([]);
  const lamports = await provider.connection.getMinimumBalanceForRentExemption(mintLen);
  const tx = new Transaction().add(
    SystemProgram.createAccount({ fromPubkey: admin.publicKey, newAccountPubkey: kp.publicKey, space: mintLen, lamports, programId: TOKEN_PROGRAM_ID }),
    createInitializeMintInstruction(kp.publicKey, 0, authority, null, TOKEN_PROGRAM_ID)
  );
  await sendAndConfirmTransaction(provider.connection, tx, [(admin as any).payer, kp]);
}

/**
 * Ensures `owner` has an ATA for `mint`; defaults to Token-2022 for resource/MagicToken flows in this suite.
 */
async function ensureATA(provider: anchor.AnchorProvider, mint: PublicKey, owner: PublicKey, payer: Keypair, programId = TOKEN_2022_PROGRAM_ID): Promise<PublicKey> {
  const ata = getAssociatedTokenAddressSync(mint, owner, true, programId);
  try {
    await getTokenAccount(provider.connection, ata, undefined, programId);
    return ata;
  } catch {
    const tx = new Transaction().add(createAssociatedTokenAccountInstruction(payer.publicKey, ata, owner, mint, programId));
    await sendAndConfirmTransaction(provider.connection, tx, [payer]);
    return ata;
  }
}

describe("Full Game Loop Integration", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const resourceManagerProgram = anchor.workspace.ResourceManager as Program<ResourceManager>;
  const magicTokenProgram = anchor.workspace.MagicToken as Program<MagicToken>;
  const itemNftProgram = anchor.workspace.ItemNft as Program<ItemNft>;
  const searchProgram = anchor.workspace.Search as Program<Search>;
  const craftingProgram = anchor.workspace.Crafting as Program<Crafting>;
  const marketplaceProgram = anchor.workspace.Marketplace as Program<Marketplace>;

  const admin = provider.wallet as anchor.Wallet;
  const gamePlayer = getOrCreateKeypair();
  let gamePlayerPda: PublicKey;

  before(async () => {
    await safeAirdrop(provider.connection, gamePlayer.publicKey, 2 * LAMPORTS_PER_SOL, (admin as any).payer);
    // Player PDA for Search program (same seeds as unit search tests).
    [gamePlayerPda] = PublicKey.findProgramAddressSync([Buffer.from("player"), gamePlayer.publicKey.toBuffer()], searchProgram.programId);
    // ATAs for all resource mints (search + mint + craft) and MagicToken (sale proceeds).
    for (const mint of state.resourceMints) {
      await ensureATA(provider, mint.publicKey, gamePlayer.publicKey, gamePlayer);
    }
    await ensureATA(provider, state.magicTokenMint!.publicKey, gamePlayer.publicKey, gamePlayer);
  });

  // initializePlayer if missing; always assert owner matches gamePlayer.
  it("1. Registers the player", async () => {
    const existingAccount = await provider.connection.getAccountInfo(gamePlayerPda);
    if (!existingAccount) {
      await searchProgram.methods.initializePlayer()
        .accounts({ owner: gamePlayer.publicKey })
        .signers([gamePlayer]).rpc();
    }
    const p = await searchProgram.account.player.fetch(gamePlayerPda);
    assert.ok(p.owner.equals(gamePlayer.publicKey));
  });

  // searchResources with mint + ATA remaining_accounts; ignore CooldownNotExpired if search tests ran first.
  it("2. Searches for resources", async () => {
    const remainingAccounts = [];
    for (let i = 0; i < 3; i++) {
      remainingAccounts.push({ pubkey: state.resourceMints[i].publicKey, isSigner: false, isWritable: true });
      const ata = getAssociatedTokenAddressSync(state.resourceMints[i].publicKey, gamePlayer.publicKey, true, TOKEN_2022_PROGRAM_ID);
      remainingAccounts.push({ pubkey: ata, isSigner: false, isWritable: true });
    }
    try {
      await searchProgram.methods.searchResources()
        .accounts({ owner: gamePlayer.publicKey })
        .remainingAccounts(remainingAccounts).signers([gamePlayer]).rpc();
    } catch (err: any) {
      // Re-run safety: same player may still be on cooldown from earlier suites in the same validator session.
      if (!err.toString().includes("CooldownNotExpired")) throw err;
    }
    const p = await searchProgram.account.player.fetch(gamePlayerPda);
    assert.isAbove(p.lastSearchTimestamp.toNumber(), 0);
  });

  // Top up specific resource indices for the Elder’s Staff recipe (amounts chosen to exceed craft costs).
  it("3. Mints resources for crafting", async () => {
    for (const res of [{ id: 0, amount: 5 }, { id: 1, amount: 10 }, { id: 2, amount: 5 }, { id: 3, amount: 5 }, { id: 5, amount: 5 }]) {
      const ata = getAssociatedTokenAddressSync(state.resourceMints[res.id].publicKey, gamePlayer.publicKey, true, TOKEN_2022_PROGRAM_ID);
      await resourceManagerProgram.methods.mintResource(new BN(res.amount))
        .accounts({ mint: state.resourceMints[res.id].publicKey, playerTokenAccount: ata })
        .rpc();
    }
  });

  // craftItem(1) = Elder’s Staff: burn resources [0,2,5], mint NFT, then sellItem for MagicToken (price index 1 = 15).
  it("4. Crafts an Elder's Staff and sells it on marketplace", async () => {
    const craftMint = Keypair.generate();
    await createStandardMint(provider, craftMint, state.itemAuthorityPda!);
    const playerItemAta = await ensureATA(provider, craftMint.publicKey, gamePlayer.publicKey, gamePlayer, TOKEN_PROGRAM_ID);
    const itemMetadataPda = PublicKey.findProgramAddressSync([Buffer.from("item_metadata"), craftMint.publicKey.toBuffer()], itemNftProgram.programId)[0];
    const metadataPda = PublicKey.findProgramAddressSync([Buffer.from("metadata"), TOKEN_METADATA_PROGRAM_ID.toBuffer(), craftMint.publicKey.toBuffer()], TOKEN_METADATA_PROGRAM_ID)[0];

    // Recipe inputs: resource mints 0, 2, 5 — each paired with gamePlayer’s Token-2022 ATA.
    const remainingAccounts = [];
    for (const resId of [0, 2, 5]) {
      remainingAccounts.push({ pubkey: state.resourceMints[resId].publicKey, isSigner: false, isWritable: true });
      const ata = getAssociatedTokenAddressSync(state.resourceMints[resId].publicKey, gamePlayer.publicKey, true, TOKEN_2022_PROGRAM_ID);
      remainingAccounts.push({ pubkey: ata, isSigner: false, isWritable: true });
    }

    await craftingProgram.methods.craftItem(1, "https://cossack.game/items/1")
      .accounts({
        player: gamePlayer.publicKey,
        itemMint: craftMint.publicKey, itemMetadata: itemMetadataPda, playerItemTokenAccount: playerItemAta, metadata: metadataPda,
      })      .remainingAccounts(remainingAccounts).signers([gamePlayer]).rpc();

    const nft = await getTokenAccount(provider.connection, playerItemAta, undefined, TOKEN_PROGRAM_ID);
    assert.equal(Number(nft.amount), 1);

    // Record MagicToken balance before sale to assert +15 (item type 1 price from initialized config).
    const sellerMagicAta = getAssociatedTokenAddressSync(state.magicTokenMint!.publicKey, gamePlayer.publicKey, true, TOKEN_2022_PROGRAM_ID);
    const before = await getTokenAccount(provider.connection, sellerMagicAta, undefined, TOKEN_2022_PROGRAM_ID);
    const balanceBefore = Number(before.amount);

    await marketplaceProgram.methods.sellItem()
      .accounts({
        seller: gamePlayer.publicKey,
        itemMint: craftMint.publicKey, sellerItemTokenAccount: playerItemAta,
        magicTokenMint: state.magicTokenMint!.publicKey,
        sellerMagicTokenAccount: sellerMagicAta,
      }).signers([gamePlayer]).rpc();

    // Item sold: NFT balance on seller ATA should be zero.
    const itemAfter = await getTokenAccount(provider.connection, playerItemAta, undefined, TOKEN_PROGRAM_ID);
    assert.equal(Number(itemAfter.amount), 0);
    const magicAfter = await getTokenAccount(provider.connection, sellerMagicAta, undefined, TOKEN_2022_PROGRAM_ID);
    assert.equal(Number(magicAfter.amount), balanceBefore + 15);
  });
});
