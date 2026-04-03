import { web3 } from "@coral-xyz/anchor";

import { accounts, getContext, pdas } from "./helpers";

async function main(): Promise<void> {
  const mintArg = process.argv[2];
  if (!mintArg) {
    throw new Error("Usage: npm run script:list -- <item-mint>");
  }

  const context = getContext();
  const { programs, user } = context;
  const itemMint = new web3.PublicKey(mintArg);

  const signature = await programs.marketplace.methods
    .listItem()
    .accounts({
      user: user.publicKey,
      gameConfig: pdas.gameConfig(),
      itemMetadata: pdas.itemMetadata(itemMint),
      itemMint,
      userItemAccount: pdas.itemAta(user.publicKey, itemMint),
      listing: pdas.listing(itemMint),
      marketplaceAuthority: pdas.marketplaceAuthority(),
      vaultItemAccount: pdas.marketplaceItemVaultAta(itemMint),
      tokenProgram: accounts.tokenProgram,
      associatedTokenProgram: accounts.associatedTokenProgram,
      systemProgram: accounts.systemProgram,
    })
    .rpc();

  console.log(
    JSON.stringify(
      {
        itemMint: itemMint.toBase58(),
        listing: pdas.listing(itemMint).toBase58(),
        vaultItemAccount: pdas.marketplaceItemVaultAta(itemMint).toBase58(),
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
