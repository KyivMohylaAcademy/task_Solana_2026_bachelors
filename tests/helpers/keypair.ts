/**
 * Keypair loading and lightweight connection helpers for integration tests.
 *
 * Uses the same JSON format as `solana-keygen` / Anchor default keypairs so tests
 * can point at an on-disk wallet without embedding secrets in code.
 */
import {
  Keypair,
  Connection,
  PublicKey,
  SystemProgram,
  Transaction,
  sendAndConfirmTransaction,
} from "@solana/web3.js";
import * as fs from "fs";

/**
 * Returns a keypair loaded from a JSON file, or generates a new random one.
 *
 * **Resolution order**
 * 1. Explicit `keypairPath` argument (highest priority).
 * 2. `PLAYER_KEYPAIR` environment variable — path to a Solana CLI–style keypair JSON
 *    (array of 64 secret-key bytes). On **devnet**, set this to a stable wallet path
 *    so every test run reuses the same player pubkey: funded balance, PDAs derived
 *    from that pubkey, and on-chain state from previous runs stay aligned with local
 *    expectations. Without it, each run gets a new `Keypair.generate()` identity and
 *    must fund and initialize accounts again.
 * 3. `Keypair.generate()` — ephemeral keypair (typical for local validator / CI).
 *
 * Tilde (`~`) in paths is expanded using `HOME`.
 */
export function getOrCreateKeypair(keypairPath?: string): Keypair {
  // Prefer explicit path, then env (devnet / shared wallet), else ephemeral.
  const resolvedPath = keypairPath || process.env.PLAYER_KEYPAIR;
  if (resolvedPath) {
    const expanded = resolvedPath.replace(/^~/, process.env.HOME || "");
    const raw: number[] = JSON.parse(fs.readFileSync(expanded, "utf-8"));
    return Keypair.fromSecretKey(Uint8Array.from(raw));
  }
  return Keypair.generate();
}

/**
 * Requests an airdrop only if `pubkey` has fewer lamports than requested.
 *
 * Avoids redundant faucet calls when the account is already funded (e.g. devnet
 * wallet reused via `PLAYER_KEYPAIR`). Returns immediately if balance is sufficient;
 * otherwise requests lamports and waits for confirmation.
 *
 * When running on devnet, the faucet may return 429 (rate-limited). If an optional
 * `payer` keypair is provided, the function falls back to a SOL transfer from that
 * wallet so tests are not blocked by faucet availability.
 *
 * @param connection — RPC connection (localnet, devnet, etc.).
 * @param pubkey — Account to top up.
 * @param lamports — Minimum desired balance; airdrop fills up to this amount from zero.
 * @param payer — Optional funded keypair used as fallback when airdrop is rate-limited.
 */
export async function safeAirdrop(
  connection: Connection,
  pubkey: PublicKey,
  lamports: number,
  payer?: Keypair,
): Promise<void> {
  const balance = await connection.getBalance(pubkey);
  if (balance >= lamports) return;
  try {
    const sig = await connection.requestAirdrop(pubkey, lamports);
    await connection.confirmTransaction(sig);
  } catch (err: any) {
    if (payer && err.toString().includes("429")) {
      const needed = lamports - balance;
      const payerBalance = await connection.getBalance(payer.publicKey);
      const reserve = 50_000_000; // 0.05 SOL reserved for payer's own fees
      const canSend = Math.min(needed, payerBalance - reserve);
      if (canSend <= 0) throw new Error("Payer has insufficient SOL for fallback transfer");
      const tx = new Transaction().add(
        SystemProgram.transfer({
          fromPubkey: payer.publicKey,
          toPubkey: pubkey,
          lamports: canSend,
        })
      );
      await sendAndConfirmTransaction(connection, tx, [payer]);
    } else {
      throw err;
    }
  }
}
