import { web3 } from "@coral-xyz/anchor";

import {
  accounts,
  ensureResourceAccounts,
  getContext,
  parseItemType,
  pdas,
  resourceRemainingAccounts,
} from "./helpers";

async function main(): Promise<void> {
  const context = getContext();
  const { programs, user, resourceMints } = context;
  await ensureResourceAccounts(context);

  const itemType = parseItemType(process.argv[2]);
  const itemMint = web3.Keypair.generate();

  const signature = await programs.crafting.methods
    .craftItem(itemType)
    .preInstructions([
      web3.ComputeBudgetProgram.setComputeUnitLimit({ units: 400_000 }),
    ])
    .accounts({
      user: user.publicKey,
      gameConfig: pdas.gameConfig(),
      craftingAuthority: pdas.craftingAuthority(),
      resourceManagerProgram: programs.resourceManager.programId,
      itemNftProgram: programs.itemNft.programId,
      itemAuthority: pdas.itemAuthority(),
      itemMint: itemMint.publicKey,
      itemTokenAccount: pdas.itemAta(user.publicKey, itemMint.publicKey),
      itemMetadata: pdas.itemMetadata(itemMint.publicKey),
      metadata: pdas.metadata(itemMint.publicKey),
      masterEdition: pdas.masterEdition(itemMint.publicKey),
      tokenMetadataProgram: accounts.tokenMetadataProgram,
      itemTokenProgram: accounts.tokenProgram,
      resourceTokenProgram: accounts.token2022Program,
      associatedTokenProgram: accounts.associatedTokenProgram,
      systemProgram: accounts.systemProgram,
      rent: accounts.rent,
    })
    .remainingAccounts(resourceRemainingAccounts(user.publicKey, resourceMints))
    .signers([itemMint])
    .rpc();

  console.log(
    JSON.stringify(
      {
        itemType,
        itemMint: itemMint.publicKey.toBase58(),
        itemMetadata: pdas.itemMetadata(itemMint.publicKey).toBase58(),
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
