import * as anchor from "@coral-xyz/anchor";
import { SystemProgram } from "@solana/web3.js";

import { findGameConfig } from "../tests/helpers/pdas";

module.exports = async function (provider: anchor.AnchorProvider) {
  anchor.setProvider(provider);

  const rmProgram = anchor.workspace.ResourceManager as any;
  const [gameConfigPda] = findGameConfig();

  await rmProgram.methods.initializeGame()
    .accounts({
      admin: provider.wallet.publicKey,
      gameConfig: gameConfigPda,
      systemProgram: SystemProgram.programId,
    })
    .rpc();

  console.log("GameConfig initialized:", gameConfigPda.toBase58());
};
