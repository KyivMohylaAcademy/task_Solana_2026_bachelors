import { web3 } from "@coral-xyz/anchor";

import { accounts, ensureRewardAccount, getContext, pdas } from "./helpers";

async function main(): Promise<void> {
  const mintArg = process.argv[2];
  if (!mintArg) {
    throw new Error("Usage: npm run script:sell -- <item-mint>");
  }

  const context = getContext();
  const { programs, user } = context;
  const itemMint = new web3.PublicKey(mintArg);
  await ensureRewardAccount(context);

  const signature = await programs.marketplace.methods
    .sellItem()
    .preInstructions([
      web3.ComputeBudgetProgram.setComputeUnitLimit({ units: 300_000 }),
    ])
    .accounts({
      user: user.publicKey,
      gameConfig: pdas.gameConfig(),
      itemMetadata: pdas.itemMetadata(itemMint),
      itemMint,
      userItemAccount: pdas.itemAta(user.publicKey, itemMint),
      marketplaceAuthority: pdas.marketplaceAuthority(),
      itemNftProgram: programs.itemNft.programId,
      magicTokenProgram: programs.magicToken.programId,
      magicAuthority: pdas.magicAuthority(),
      magicTokenMint: pdas.magicMint(),
      userRewardAccount: pdas.rewardAta(user.publicKey, pdas.magicMint()),
      nftTokenProgram: accounts.tokenProgram,
      rewardTokenProgram: accounts.token2022Program,
      associatedTokenProgram: accounts.associatedTokenProgram,
      systemProgram: accounts.systemProgram,
    })
    .rpc();

  console.log(
    JSON.stringify(
      {
        itemMint: itemMint.toBase58(),
        rewardAccount: pdas.rewardAta(user.publicKey, pdas.magicMint()).toBase58(),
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
