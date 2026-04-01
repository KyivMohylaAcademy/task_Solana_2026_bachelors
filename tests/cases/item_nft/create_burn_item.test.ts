import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import {
  Keypair,
  PublicKey,
  SystemProgram,
  Transaction,
  sendAndConfirmTransaction,
} from "@solana/web3.js";
import {
  TOKEN_PROGRAM_ID,
  getAssociatedTokenAddressSync,
  getAccount as getTokenAccount,
  createInitializeMintInstruction,
  createAssociatedTokenAccountInstruction,
  getMintLen,
} from "@solana/spl-token";
import { assert } from "chai";
import { ItemNft } from "../../../target/types/item_nft";
import { state } from "../../shared_state";

const TOKEN_METADATA_PROGRAM_ID = new PublicKey("metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s");

/**
 * Creates a classic SPL Token mint (`TOKEN_PROGRAM_ID`, not Token-2022) for item NFT supply,
 * with `authority` as freeze/mint authority and zero decimals.
 */
async function createStandardMint(provider: anchor.AnchorProvider, mintKeypair: Keypair, authority: PublicKey): Promise<void> {
  const admin = provider.wallet as anchor.Wallet;
  const mintLen = getMintLen([]);
  // Rent-exempt lamports for a minimal SPL mint account (no extensions).
  const lamports = await provider.connection.getMinimumBalanceForRentExemption(mintLen);
  const tx = new Transaction().add(
    SystemProgram.createAccount({
      fromPubkey: admin.publicKey, newAccountPubkey: mintKeypair.publicKey,
      space: mintLen, lamports, programId: TOKEN_PROGRAM_ID,
    }),
    createInitializeMintInstruction(mintKeypair.publicKey, 0, authority, null, TOKEN_PROGRAM_ID)
  );
  await sendAndConfirmTransaction(provider.connection, tx, [(admin as any).payer, mintKeypair]);
}

/**
 * Resolves the associated token account for `owner` and `mint`; creates it if missing.
 */
async function ensureATA(provider: anchor.AnchorProvider, mint: PublicKey, owner: PublicKey, payer: Keypair, programId = TOKEN_PROGRAM_ID): Promise<PublicKey> {
  const ata = getAssociatedTokenAddressSync(mint, owner, true, programId);
  try {
    // ATA already exists — no creation instruction needed.
    await getTokenAccount(provider.connection, ata, undefined, programId);
    return ata;
  } catch {
    // Create associated token account for classic SPL Token mint.
    const tx = new Transaction().add(createAssociatedTokenAccountInstruction(payer.publicKey, ata, owner, mint, programId));
    await sendAndConfirmTransaction(provider.connection, tx, [payer]);
    return ata;
  }
}

/**
 * Tests creating and burning NFT-backed items: Metaplex metadata, item program state,
 * balance checks, burn flow, and rejection of invalid item types.
 */
describe("Item NFT — Create & Burn", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.ItemNft as Program<ItemNft>;
  const admin = provider.wallet as anchor.Wallet;
  let testItemMint: Keypair;

  /**
   * Mints item type 0 (“Cossack Saber”), asserts NFT balance is 1 and program metadata matches owner/type.
   */
  it("creates an NFT item (Cossack Saber)", async () => {
    testItemMint = Keypair.generate();
    await createStandardMint(provider, testItemMint, state.itemAuthorityPda!);
    const ata = await ensureATA(provider, testItemMint.publicKey, admin.publicKey, (admin as any).payer, TOKEN_PROGRAM_ID);

    // Item program’s per-mint metadata PDA.
    const itemMetadataPda = PublicKey.findProgramAddressSync(
      [Buffer.from("item_metadata"), testItemMint.publicKey.toBuffer()], program.programId
    )[0];
    // Metaplex token metadata account for the same mint (standard layout).
    const metadataPda = PublicKey.findProgramAddressSync(
      [Buffer.from("metadata"), TOKEN_METADATA_PROGRAM_ID.toBuffer(), testItemMint.publicKey.toBuffer()], TOKEN_METADATA_PROGRAM_ID
    )[0];

    await program.methods
      .createItem(0, "Cossack Saber", "SABER", "https://cossack.game/items/0")
      .accounts({
        mint: testItemMint.publicKey,
        ownerTokenAccount: ata, owner: admin.publicKey, metadata: metadataPda, payer: admin.publicKey,
      })
      .rpc();

    const account = await getTokenAccount(provider.connection, ata, undefined, TOKEN_PROGRAM_ID);
    // One NFT = one token with decimals 0.
    assert.equal(Number(account.amount), 1);
    const itemMeta = await program.account.itemMetadata.fetch(itemMetadataPda);
    assert.equal(itemMeta.itemType, 0);
    assert.ok(itemMeta.owner.equals(admin.publicKey));
  });

  /**
   * Burns the item from the owner’s ATA and expects zero balance afterward.
   */
  it("burns an NFT item", async () => {
    const ata = getAssociatedTokenAddressSync(testItemMint.publicKey, admin.publicKey, true, TOKEN_PROGRAM_ID);
    const itemMetadataPda = PublicKey.findProgramAddressSync(
      [Buffer.from("item_metadata"), testItemMint.publicKey.toBuffer()], program.programId
    )[0];

    await program.methods.burnItem().accounts({
      mint: testItemMint.publicKey,
      ownerTokenAccount: ata, owner: admin.publicKey,
    }).rpc();

    const account = await getTokenAccount(provider.connection, ata, undefined, TOKEN_PROGRAM_ID);
    assert.equal(Number(account.amount), 0);
  });

  /**
   * `createItem` with an out-of-range item type must fail with `InvalidItemType`.
   */
  it("rejects invalid item type (10)", async () => {
    const badMint = Keypair.generate();
    await createStandardMint(provider, badMint, state.itemAuthorityPda!);
    const ata = await ensureATA(provider, badMint.publicKey, admin.publicKey, (admin as any).payer, TOKEN_PROGRAM_ID);
    const itemMetadataPda = PublicKey.findProgramAddressSync(
      [Buffer.from("item_metadata"), badMint.publicKey.toBuffer()], program.programId
    )[0];
    const metadataPda = PublicKey.findProgramAddressSync(
      [Buffer.from("metadata"), TOKEN_METADATA_PROGRAM_ID.toBuffer(), badMint.publicKey.toBuffer()], TOKEN_METADATA_PROGRAM_ID
    )[0];

    try {
      await program.methods
        .createItem(10, "Invalid", "INV", "https://invalid")
        .accounts({
          mint: badMint.publicKey,
          ownerTokenAccount: ata, owner: admin.publicKey, metadata: metadataPda, payer: admin.publicKey,
        })
        .rpc();
      assert.fail("Expected error");
    } catch (err: any) {
      assert.include(err.toString(), "InvalidItemType");
    }
  });
});
