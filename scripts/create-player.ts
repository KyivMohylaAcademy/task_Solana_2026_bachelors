import { accounts, ensureResourceAccounts, getContext, pdas } from "./helpers";

async function main(): Promise<void> {
  const context = getContext();
  const { programs, user } = context;
  await ensureResourceAccounts(context);

  const signature = await programs.search.methods
    .initPlayer()
    .accounts({
      user: user.publicKey,
      player: pdas.player(user.publicKey),
      systemProgram: accounts.systemProgram,
    })
    .rpc();

  console.log(
    JSON.stringify(
      {
        player: pdas.player(user.publicKey).toBase58(),
        owner: user.publicKey.toBase58(),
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

