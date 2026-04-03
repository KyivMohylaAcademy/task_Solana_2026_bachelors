import {
  accounts,
  ensureResourceAccounts,
  getContext,
  pdas,
  resourceRemainingAccounts,
} from "./helpers";

async function main(): Promise<void> {
  const context = getContext();
  const { programs, user, resourceMints } = context;
  await ensureResourceAccounts(context);

  const signature = await programs.search.methods
    .searchResources()
    .accounts({
      user: user.publicKey,
      player: pdas.player(user.publicKey),
      gameConfig: pdas.gameConfig(),
      searchAuthority: pdas.searchAuthority(),
      resourceAuthority: pdas.resourceAuthority(),
      resourceManagerProgram: programs.resourceManager.programId,
      tokenProgram: accounts.token2022Program,
    })
    .remainingAccounts(resourceRemainingAccounts(user.publicKey, resourceMints))
    .rpc();

  console.log(
    JSON.stringify(
      {
        player: pdas.player(user.publicKey).toBase58(),
        signature,
      },
      null,
      2,
    ),
  );
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});

