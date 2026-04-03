import { web3 } from "@coral-xyz/anchor";

import { accounts, getContext, pdas } from "./helpers";

async function main(): Promise<void> {
  const mintArg = process.argv[2];
  const recipientArg = process.argv[3];
  if (!mintArg || !recipientArg) {
    throw new Error("Usage: npm run script:transfer -- <item-mint> <recipient-pubkey>");
  }

  const context = getContext();
  const { programs, user } = context;
  const itemMint = new web3.PublicKey(mintArg);
  const recipient = new web3.PublicKey(recipientArg);

  const signature = await programs.itemNft.methods
    .transferItem()
    .accounts({
      owner: user.publicKey,
      recipient,
      itemMetadata: pdas.itemMetadata(itemMint),
      itemMint,
      ownerItemAccount: pdas.itemAta(user.publicKey, itemMint),
      recipientItemAccount: pdas.itemAta(recipient, itemMint),
      tokenProgram: accounts.tokenProgram,
      associatedTokenProgram: accounts.associatedTokenProgram,
      systemProgram: accounts.systemProgram,
    })
    .rpc();

  console.log(
    JSON.stringify(
      {
        owner: user.publicKey.toBase58(),
        recipient: recipient.toBase58(),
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
