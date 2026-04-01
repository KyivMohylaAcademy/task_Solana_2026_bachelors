/**
 * Tests the Crafting program: crafting an item by burning the required resource tokens (supplied via
 * `remaining_accounts` as mint + player ATA pairs) and minting the item NFT, plus rejecting an undefined
 * item type index.
 */
import * as anchor from "@coral-xyz/anchor";
import { Program, BN } from "@coral-xyz/anchor";
import { Keypair, PublicKey, SystemProgram, Transaction, sendAndConfirmTransaction } from "@solana/web3.js";
import { TOKEN_2022_PROGRAM_ID, TOKEN_PROGRAM_ID, getAssociatedTokenAddressSync, getAccount as getTokenAccount, createInitializeMintInstruction, createAssociatedTokenAccountInstruction, getMintLen } from "@solana/spl-token";
import { assert } from "chai";
import { Crafting } from "../../../target/types/crafting";
import { ResourceManager } from "../../../target/types/resource_manager";
import { ItemNft } from "../../../target/types/item_nft";
import { state } from "../../shared_state";

const TOKEN_METADATA_PROGRAM_ID = new PublicKey("metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s");

/**
 * Creates a legacy SPL mint (decimals 0) with `kp` as the new mint account; rent paid by provider wallet.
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
 * Ensures a legacy-token ATA exists for `owner`; creates it if absent so mints/burns can target it.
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

describe("Crafting — Craft Item", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const craftingProgram = anchor.workspace.Crafting as Program<Crafting>;
  const resourceManagerProgram = anchor.workspace.ResourceManager as Program<ResourceManager>;
  const itemNftProgram = anchor.workspace.ItemNft as Program<ItemNft>;
  const admin = provider.wallet as anchor.Wallet;

  // Mint recipe inputs on Token-2022 resource mints, then craft item type 0 (Cossack Saber) and assert 1 NFT in ATA.
  it("crafts a Cossack Saber (1 WOOD + 3 IRON + 1 LEATHER)", async () => {
    // Pre-fund admin ATAs: WOOD(0)×1, IRON(1)×3, LEATHER(3)×1 — matches on-chain recipe for item 0.
    for (const res of [{ id: 0, amount: 1 }, { id: 1, amount: 3 }, { id: 3, amount: 1 }]) {
      const ata = await ensureATA(provider, state.resourceMints[res.id].publicKey, admin.publicKey, (admin as any).payer, TOKEN_2022_PROGRAM_ID);
      await resourceManagerProgram.methods.mintResource(new BN(res.amount))
        .accounts({ mint: state.resourceMints[res.id].publicKey, playerTokenAccount: ata })
        .rpc();
    }

    const craftMint = Keypair.generate();
    await createStandardMint(provider, craftMint, state.itemAuthorityPda!);
    const playerItemAta = await ensureATA(provider, craftMint.publicKey, admin.publicKey, (admin as any).payer, TOKEN_PROGRAM_ID);
    const itemMetadataPda = PublicKey.findProgramAddressSync([Buffer.from("item_metadata"), craftMint.publicKey.toBuffer()], itemNftProgram.programId)[0];
    const metadataPda = PublicKey.findProgramAddressSync([Buffer.from("metadata"), TOKEN_METADATA_PROGRAM_ID.toBuffer(), craftMint.publicKey.toBuffer()], TOKEN_METADATA_PROGRAM_ID)[0];

    // remaining_accounts: each resource mint (writable) then admin’s ATA for that mint (writable) for burns.
    const remainingAccounts = [];
    for (const resId of [0, 1, 3]) {
      remainingAccounts.push({ pubkey: state.resourceMints[resId].publicKey, isSigner: false, isWritable: true });
      const ata = getAssociatedTokenAddressSync(state.resourceMints[resId].publicKey, admin.publicKey, true, TOKEN_2022_PROGRAM_ID);
      remainingAccounts.push({ pubkey: ata, isSigner: false, isWritable: true });
    }

    await craftingProgram.methods.craftItem(0, "https://cossack.game/items/0")
      .accounts({
        player: admin.publicKey,
        itemMint: craftMint.publicKey, itemMetadata: itemMetadataPda, playerItemTokenAccount: playerItemAta, metadata: metadataPda,
      })      .remainingAccounts(remainingAccounts).rpc();

    // Crafting mints exactly one item token into the player’s item ATA.
    const nft = await getTokenAccount(provider.connection, playerItemAta, undefined, TOKEN_PROGRAM_ID);
    assert.equal(Number(nft.amount), 1);
  });

  // Item type 99 is not defined in the program’s recipe table — expect InvalidItemType.
  it("rejects crafting with invalid item type", async () => {
    const badMint = Keypair.generate();
    await createStandardMint(provider, badMint, state.itemAuthorityPda!);
    const ata = await ensureATA(provider, badMint.publicKey, admin.publicKey, (admin as any).payer, TOKEN_PROGRAM_ID);
    const itemMetadataPda = PublicKey.findProgramAddressSync([Buffer.from("item_metadata"), badMint.publicKey.toBuffer()], itemNftProgram.programId)[0];
    const metadataPda = PublicKey.findProgramAddressSync([Buffer.from("metadata"), TOKEN_METADATA_PROGRAM_ID.toBuffer(), badMint.publicKey.toBuffer()], TOKEN_METADATA_PROGRAM_ID)[0];

    try {
      await craftingProgram.methods.craftItem(99, "https://invalid")
        .accounts({
          player: admin.publicKey,
          itemMint: badMint.publicKey, itemMetadata: itemMetadataPda, playerItemTokenAccount: ata, metadata: metadataPda,
        }).rpc();
      assert.fail("Expected error");
    } catch (err: any) {
      assert.include(err.toString(), "InvalidItemType");
    }
  });
});
