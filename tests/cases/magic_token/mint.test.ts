import * as anchor from "@coral-xyz/anchor";
import { Program, BN } from "@coral-xyz/anchor";
import {
  Keypair,
  PublicKey,
  Transaction,
  sendAndConfirmTransaction,
  SYSVAR_INSTRUCTIONS_PUBKEY,
} from "@solana/web3.js";
import {
  TOKEN_2022_PROGRAM_ID,
  getAssociatedTokenAddressSync,
  getAccount as getTokenAccount,
  createAssociatedTokenAccountInstruction,
} from "@solana/spl-token";
import { assert } from "chai";
import { MagicToken } from "../../../target/types/magic_token";
import { state } from "../../shared_state";

/**
 * Resolves the associated token account for `owner` and `mint`; creates it if missing.
 */
async function ensureATA(
  provider: anchor.AnchorProvider,
  mint: PublicKey,
  owner: PublicKey,
  payer: Keypair,
  programId: PublicKey = TOKEN_2022_PROGRAM_ID
): Promise<PublicKey> {
  const ata = getAssociatedTokenAddressSync(mint, owner, true, programId);
  try {
    await getTokenAccount(provider.connection, ata, undefined, programId);
    return ata;
  } catch {
    const tx = new Transaction().add(
      createAssociatedTokenAccountInstruction(payer.publicKey, ata, owner, mint, programId)
    );
    await sendAndConfirmTransaction(provider.connection, tx, [payer]);
    return ata;
  }
}

/**
 * Tests that direct invocation of `mintMagicToken` is rejected.
 * MagicToken minting is only allowed via CPI from the marketplace program.
 */
describe("Magic Token — Mint", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.MagicToken as Program<MagicToken>;
  const admin = provider.wallet as anchor.Wallet;

  /**
   * Direct call to `mintMagicToken` must fail because the caller is not the
   * authorized minter (marketplace program). The Instructions sysvar check
   * sees magic_token as the top-level program, not marketplace.
   */
  it("rejects direct minting (not via marketplace CPI)", async () => {
    const ata = await ensureATA(provider, state.magicTokenMint!.publicKey, admin.publicKey, (admin as any).payer);
    try {
      await program.methods
        .mintMagicToken(new BN(100))
        .accounts({
          mint: state.magicTokenMint!.publicKey,
          playerTokenAccount: ata,
          instructionsSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
        })
        .rpc();
      assert.fail("Expected error");
    } catch (err: any) {
      assert.include(err.toString(), "Unauthorized");
    }
  });

  /**
   * Direct call with zero amount is also rejected — the CPI caller check
   * runs before the amount validation.
   */
  it("rejects direct minting with zero amount", async () => {
    const ata = getAssociatedTokenAddressSync(state.magicTokenMint!.publicKey, admin.publicKey, true, TOKEN_2022_PROGRAM_ID);
    try {
      await program.methods
        .mintMagicToken(new BN(0))
        .accounts({
          mint: state.magicTokenMint!.publicKey,
          playerTokenAccount: ata,
          instructionsSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
        })
        .rpc();
      assert.fail("Expected error");
    } catch (err: any) {
      assert.include(err.toString(), "Unauthorized");
    }
  });
});
