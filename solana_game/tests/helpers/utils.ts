import { Connection, PublicKey } from "@solana/web3.js";

export async function airdrop(
  connection: Connection,
  to: PublicKey,
  lamports: number
): Promise<void> {
  const sig = await connection.requestAirdrop(to, lamports);
  const { blockhash, lastValidBlockHeight } = await connection.getLatestBlockhash();
  await connection.confirmTransaction({ signature: sig, blockhash, lastValidBlockHeight }, "confirmed");
}
