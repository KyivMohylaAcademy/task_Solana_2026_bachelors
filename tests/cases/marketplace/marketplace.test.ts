/**
 * Tests Marketplace program behavior: `GameConfig` initialization (admin, resource mints, MagicToken mint,
 * item price table) and selling an item NFT for MagicToken — verifying the item token is burned/transferred
 * away and the seller’s MagicToken balance increases by the configured price.
 */
import * as anchor from "@coral-xyz/anchor";
import { Program, BN } from "@coral-xyz/anchor";
import { Keypair, PublicKey, SystemProgram, Transaction, sendAndConfirmTransaction } from "@solana/web3.js";
import { TOKEN_2022_PROGRAM_ID, TOKEN_PROGRAM_ID, getAssociatedTokenAddressSync, getAccount as getTokenAccount, createInitializeMintInstruction, createAssociatedTokenAccountInstruction, getMintLen } from "@solana/spl-token";
import { assert } from "chai";
import { Marketplace } from "../../../target/types/marketplace";
import { ItemNft } from "../../../target/types/item_nft";
import { MagicToken } from "../../../target/types/magic_token";
import { state } from "../../shared_state";

const TOKEN_METADATA_PROGRAM_ID = new PublicKey("metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s");

/**
 * Creates a new SPL Token (legacy program) mint account with decimals 0, funded by the provider wallet.
 * `authority` becomes the mint authority (here, the item program’s PDA for NFT minting flows).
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
 * Ensures an ATA exists for `owner` × `mint` (legacy Token program by default); creates it if missing.
 */
async function ensureATA(provider: anchor.AnchorProvider, mint: PublicKey, owner: PublicKey, payer: Keypair, programId = TOKEN_PROGRAM_ID): Promise<PublicKey> {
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

describe("Marketplace — Config & Sell", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const marketplaceProgram = anchor.workspace.Marketplace as Program<Marketplace>;
  const itemNftProgram = anchor.workspace.ItemNft as Program<ItemNft>;
  const magicTokenProgram = anchor.workspace.MagicToken as Program<MagicToken>;
  const admin = provider.wallet as anchor.Wallet;

  before(() => {
    // Single global config PDA for marketplace pricing and mint references.
    [state.gameConfigPda] = PublicKey.findProgramAddressSync([Buffer.from("game_config")], marketplaceProgram.programId);
  });

  it("initializes game config", async () => {
    const existing = await provider.connection.getAccountInfo(state.gameConfigPda!);
    if (!existing) {
      const itemPrices = [new BN(10), new BN(15), new BN(20), new BN(25)];
      await marketplaceProgram.methods
        .initializeGameConfig(state.resourceMints.map((m) => m.publicKey) as any, state.magicTokenMint!.publicKey, itemPrices as any)
        .accounts({ admin: admin.publicKey })
        .rpc();
    }

    const config = await marketplaceProgram.account.gameConfig.fetch(state.gameConfigPda!);
    assert.ok(config.admin.equals(admin.publicKey));
    assert.ok(config.magicTokenMint.equals(state.magicTokenMint!.publicKey));
    assert.equal(config.itemPrices[0].toNumber(), 10);
    assert.equal(config.itemPrices[3].toNumber(), 25);
  });

  // Flow: mint item NFT (type 0) → sell on marketplace → item balance 0, MagicToken + price for type 0 (10).
  it("sells an item and receives MagicToken", async () => {
    const sellMint = Keypair.generate();
    await createStandardMint(provider, sellMint, state.itemAuthorityPda!);
    const sellerItemAta = await ensureATA(provider, sellMint.publicKey, admin.publicKey, (admin as any).payer, TOKEN_PROGRAM_ID);

    // Item program metadata PDA + Metaplex metadata account for the NFT.
    const itemMetadataPda = PublicKey.findProgramAddressSync([Buffer.from("item_metadata"), sellMint.publicKey.toBuffer()], itemNftProgram.programId)[0];
    const metadataPda = PublicKey.findProgramAddressSync([Buffer.from("metadata"), TOKEN_METADATA_PROGRAM_ID.toBuffer(), sellMint.publicKey.toBuffer()], TOKEN_METADATA_PROGRAM_ID)[0];

    await itemNftProgram.methods
      .createItem(0, "Cossack Saber", "SABER", "https://cossack.game/items/0")
      .accounts({
        mint: sellMint.publicKey,
        ownerTokenAccount: sellerItemAta, owner: admin.publicKey, metadata: metadataPda, payer: admin.publicKey,
      }).rpc();

    const sellerMagicAta = await ensureATA(provider, state.magicTokenMint!.publicKey, admin.publicKey, (admin as any).payer, TOKEN_2022_PROGRAM_ID);
    const before = await getTokenAccount(provider.connection, sellerMagicAta, undefined, TOKEN_2022_PROGRAM_ID);
    const balanceBefore = Number(before.amount);

    await marketplaceProgram.methods.sellItem()
      .accounts({
        seller: admin.publicKey,
        itemMint: sellMint.publicKey, sellerItemTokenAccount: sellerItemAta,
        magicTokenMint: state.magicTokenMint!.publicKey,
        sellerMagicTokenAccount: sellerMagicAta,
      }).rpc();

    // NFT burned or transferred out — seller’s item ATA should hold zero.
    const itemAfter = await getTokenAccount(provider.connection, sellerItemAta, undefined, TOKEN_PROGRAM_ID);
    assert.equal(Number(itemAfter.amount), 0);
    const magicAfter = await getTokenAccount(provider.connection, sellerMagicAta, undefined, TOKEN_2022_PROGRAM_ID);
    // Item type 0 price from config is 10.
    assert.equal(Number(magicAfter.amount), balanceBefore + 10);
  });
});
