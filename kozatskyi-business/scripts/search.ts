import { TOKEN_2022_PROGRAM_ID } from "@solana/spl-token";

import {
  allowAlreadyProcessed,
  assertRpcAvailable,
  ensurePlayer,
  ensureResourceAccounts,
  fetchBalances,
  fetchGameConfig,
  loadPrograms,
  loadProvider,
  parseArgs,
  printKeyValue,
  RESOURCE_NAMES,
  resourceRemainingAccounts,
  usageAndExit,
} from "./common";

async function main() {
  const args = parseArgs();
  if (args.help) {
    usageAndExit([
      "Usage: yarn script:search [--url RPC_URL] [--wallet PATH]",
      "Runs one resource search for the current wallet and prints minted resource deltas.",
    ]);
  }

  const provider = loadProvider(args);
  await assertRpcAvailable(provider);
  const programs = loadPrograms(provider);
  const player = await ensurePlayer(programs, provider);
  const { address: gameConfig, account } = await fetchGameConfig(programs);
  const tokenAccounts = await ensureResourceAccounts(
    provider,
    account.resourceMints,
    provider.wallet.publicKey
  );
  const before = await fetchBalances(provider, tokenAccounts);

  await allowAlreadyProcessed(
    programs.search.methods
      .searchResources()
      .accountsStrict({
        owner: provider.wallet.publicKey,
        player,
        gameConfig,
        resourceManagerProgram: programs.resourceManager.programId,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
      })
      .remainingAccounts(
        resourceRemainingAccounts(account.resourceMints, tokenAccounts)
      )
      .rpc()
  );

  const after = await fetchBalances(provider, tokenAccounts);
  console.log("Search complete.");
  printKeyValue("PlayerPDA", player.toBase58());
  for (let index = 0; index < RESOURCE_NAMES.length; index += 1) {
    const delta = after[index].amount - before[index].amount;
    printKeyValue(
      `${RESOURCE_NAMES[index]} minted`,
      delta > 0n ? delta.toString() : "0"
    );
    printKeyValue(
      `${RESOURCE_NAMES[index]} balance`,
      after[index].amount.toString()
    );
  }
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
