import { web3 } from "@coral-xyz/anchor";

import { accounts, ensureRewardAccount, getContext, pdas } from "./helpers";

async function main(): Promise<void> {
  const mintArg = process.argv[2];
  const sellerArg = process.argv[3];
  if (!mintArg || !sellerArg) {
    throw new Error("Usage: npm run script:buy -- <item-mint> <seller-pubkey>");
  }

  const context = getContext();
  const { programs, user } = context;
  const itemMint = new web3.PublicKey(mintArg);
  const seller = new web3.PublicKey(sellerArg);
  await ensureRewardAccount(context);

  const signature = await programs.marketplace.methods
    .purchaseItem()
    .preInstructions([
      web3.ComputeBudgetProgram.setComputeUnitLimit({ units: 400_000 }),
    ])
    .accounts({
      buyer: user.publicKey,
      seller,
      gameConfig: pdas.gameConfig(),
      listing: pdas.listing(itemMint),
      itemMetadata: pdas.itemMetadata(itemMint),
      itemMint,
      vaultItemAccount: pdas.marketplaceItemVaultAta(itemMint),
      buyerItemAccount: pdas.itemAta(user.publicKey, itemMint),
      marketplaceAuthority: pdas.marketplaceAuthority(),
      itemNftProgram: programs.itemNft.programId,
      magicTokenMint: pdas.magicMint(),
      buyerRewardAccount: pdas.rewardAta(user.publicKey, pdas.magicMint()),
      sellerRewardAccount: pdas.rewardAta(seller, pdas.magicMint()),
      nftTokenProgram: accounts.tokenProgram,
      rewardTokenProgram: accounts.token2022Program,
      associatedTokenProgram: accounts.associatedTokenProgram,
      systemProgram: accounts.systemProgram,
    })
    .rpc();

  console.log(
    JSON.stringify(
      {
        buyer: user.publicKey.toBase58(),
        seller: seller.toBase58(),
        itemMint: itemMint.toBase58(),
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
