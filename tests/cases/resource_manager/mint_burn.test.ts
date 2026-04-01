/**
 * Tests minting and burning resource SPL tokens (Token-2022) through the program.
 * Assumes resource mints and authority are already initialized in prior suite steps.
 */
import * as anchor from "@coral-xyz/anchor";
import { Program, BN } from "@coral-xyz/anchor";
import {
  PublicKey,
  Keypair,
  Transaction,
  sendAndConfirmTransaction,
} from "@solana/web3.js";
import {
  TOKEN_2022_PROGRAM_ID,
  getAssociatedTokenAddressSync,
  getAccount as getTokenAccount,
  createAssociatedTokenAccountInstruction,
} from "@solana/spl-token";
import { assert } from "chai";
import { ResourceManager } from "../../../target/types/resource_manager";
import { state } from "../../shared_state";

/**
 * Returns the associated token account (ATA) for `mint` and `owner` under `programId`.
 * If the ATA does not exist yet, creates it with `payer` funding the rent and signs the tx.
 *
 * @param provider - Used for RPC and confirmation.
 * @param mint - SPL mint (Token-2022 by default).
 * @param owner - Wallet that will own the ATA.
 * @param payer - Signer that pays for ATA creation when needed.
 * @param programId - Token program id (defaults to Token-2022).
 */
async function ensureATA(
  provider: anchor.AnchorProvider,
  mint: PublicKey,
  owner: PublicKey,
  payer: Keypair,
  programId: PublicKey = TOKEN_2022_PROGRAM_ID
): Promise<PublicKey> {
  // `allowOwnerOffCurve: true` matches common wallet / PDA owner patterns.
  const ata = getAssociatedTokenAddressSync(mint, owner, true, programId);
  try {
    // Fast path: ATA already allocated on-chain.
    await getTokenAccount(provider.connection, ata, undefined, programId);
    return ata;
  } catch {
    // Create ATA instruction only runs when getAccount threw (account missing).
    const tx = new Transaction().add(
      createAssociatedTokenAccountInstruction(payer.publicKey, ata, owner, mint, programId)
    );
    await sendAndConfirmTransaction(provider.connection, tx, [payer]);
    return ata;
  }
}

/**
 * Exercises `mintResource` / `burnResource` for non-zero amounts, balance changes,
 * and program rejection of zero-amount mint and burn (InvalidAmount).
 */
describe("Resource Manager — Mint & Burn", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.ResourceManager as Program<ResourceManager>;
  const admin = provider.wallet as anchor.Wallet;

  it("mints resources to a player's token account", async () => {
    const ata = await ensureATA(provider, state.resourceMints[0].publicKey, admin.publicKey, (admin as any).payer);

    const before = await getTokenAccount(provider.connection, ata, undefined, TOKEN_2022_PROGRAM_ID);
    const balanceBefore = Number(before.amount);

    await program.methods
      .mintResource(new BN(5))
      .accounts({
        mint: state.resourceMints[0].publicKey,
        playerTokenAccount: ata,
      })
      .rpc();

    const after = await getTokenAccount(provider.connection, ata, undefined, TOKEN_2022_PROGRAM_ID);
    assert.equal(Number(after.amount), balanceBefore + 5);
  });

  it("burns resources from a player's token account", async () => {
    const ata = getAssociatedTokenAddressSync(state.resourceMints[0].publicKey, admin.publicKey, true, TOKEN_2022_PROGRAM_ID);

    const before = await getTokenAccount(provider.connection, ata, undefined, TOKEN_2022_PROGRAM_ID);
    const balanceBefore = Number(before.amount);

    await program.methods
      .burnResource(new BN(2))
      .accounts({
        mint: state.resourceMints[0].publicKey,
        playerTokenAccount: ata,
        player: admin.publicKey,
      })
      .rpc();

    const after = await getTokenAccount(provider.connection, ata, undefined, TOKEN_2022_PROGRAM_ID);
    assert.equal(Number(after.amount), balanceBefore - 2);
  });

  it("rejects burn with zero amount", async () => {
    const ata = getAssociatedTokenAddressSync(state.resourceMints[0].publicKey, admin.publicKey, true, TOKEN_2022_PROGRAM_ID);
    try {
      // Zero burn must not clear state silently; program should surface InvalidAmount.
      await program.methods
        .burnResource(new BN(0))
        .accounts({
          mint: state.resourceMints[0].publicKey,
          playerTokenAccount: ata,
          player: admin.publicKey,
        })
        .rpc();
      assert.fail("Expected error");
    } catch (err: any) {
      assert.include(err.toString(), "InvalidAmount");
    }
  });

  it("rejects mint with zero amount", async () => {
    const ata = getAssociatedTokenAddressSync(state.resourceMints[0].publicKey, admin.publicKey, true, TOKEN_2022_PROGRAM_ID);
    try {
      // Symmetric guard: minting 0 should also be rejected.
      await program.methods
        .mintResource(new BN(0))
        .accounts({
          mint: state.resourceMints[0].publicKey,
          playerTokenAccount: ata,
        })
        .rpc();
      assert.fail("Expected error");
    } catch (err: any) {
      assert.include(err.toString(), "InvalidAmount");
    }
  });
});
