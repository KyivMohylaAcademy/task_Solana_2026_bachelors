import { allowAlreadyProcessed } from "./common";
import * as anchor from "@coral-xyz/anchor";

import {
  assertRpcAvailable,
  getPlayerPda,
  loadPrograms,
  loadProvider,
  parseArgs,
  printKeyValue,
  usageAndExit,
} from "./common";

async function main() {
  const args = parseArgs();
  if (args.help) {
    usageAndExit([
      "Usage: yarn script:init-player [--url RPC_URL] [--wallet PATH]",
      "Creates the player cooldown PDA for the current wallet if it does not exist.",
    ]);
  }

  const provider = loadProvider(args);
  await assertRpcAvailable(provider);
  const programs = loadPrograms(provider);
  const player = getPlayerPda(
    provider.wallet.publicKey,
    programs.search.programId
  );

  try {
    const existing = await programs.search.account.player.fetch(player);
    console.log("Player already initialized.");
    printKeyValue("Owner", existing.owner.toBase58());
    printKeyValue("PlayerPDA", player.toBase58());
    return;
  } catch (_error) {
    // Create the PDA below.
  }

  await allowAlreadyProcessed(
    programs.search.methods
      .initializePlayer()
      .accountsStrict({
        owner: provider.wallet.publicKey,
        player,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc()
  );

  console.log("Player initialized.");
  printKeyValue("Owner", provider.wallet.publicKey.toBase58());
  printKeyValue("PlayerPDA", player.toBase58());
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
