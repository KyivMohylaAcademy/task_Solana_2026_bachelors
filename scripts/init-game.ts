import { accounts, BN, ITEM_PRICES, getContext, pdas } from "./helpers";

async function main(): Promise<void> {
  const context = getContext();
  const { programs, user, resourceMints } = context;

  const magicSignature = await programs.magicToken.methods
    .initializeMagicToken()
    .accounts({
      admin: user.publicKey,
      magicAuthority: pdas.magicAuthority(),
      magicTokenMint: pdas.magicMint(),
      tokenProgram: accounts.token2022Program,
      systemProgram: accounts.systemProgram,
    })
    .rpc();

  const gameSignature = await programs.resourceManager.methods
    .initializeGame(ITEM_PRICES.map((price) => new BN(price)))
    .accounts({
      admin: user.publicKey,
      gameConfig: pdas.gameConfig(),
      resourceAuthority: pdas.resourceAuthority(),
      woodMint: resourceMints[0],
      ironMint: resourceMints[1],
      goldMint: resourceMints[2],
      leatherMint: resourceMints[3],
      stoneMint: resourceMints[4],
      diamondMint: resourceMints[5],
      magicTokenMint: pdas.magicMint(),
      tokenProgram: accounts.token2022Program,
      systemProgram: accounts.systemProgram,
    })
    .rpc();

  console.log(
    JSON.stringify(
      {
        magicTokenMint: pdas.magicMint().toBase58(),
        gameConfig: pdas.gameConfig().toBase58(),
        resourceMints: resourceMints.map((mint) => mint.toBase58()),
        signatures: {
          initializeMagicToken: magicSignature,
          initializeGame: gameSignature,
        },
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
