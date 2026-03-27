import * as anchor from "@coral-xyz/anchor";
import { Keypair } from "@solana/web3.js";
import {
  getAssociatedTokenAddressSync,
  TOKEN_2022_PROGRAM_ID,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";

import {
  allowAlreadyProcessed,
  assertRpcAvailable,
  ensureResourceAccounts,
  fetchGameConfig,
  getItemMetadataPda,
  getMasterEditionPda,
  getMetadataPda,
  ITEM_NAMES,
  loadPrograms,
  loadProvider,
  parseArgs,
  parseItemType,
  printKeyValue,
  resourceRemainingAccounts,
  TOKEN_METADATA_PROGRAM_ID,
  usageAndExit,
} from "./common";

async function main() {
  const args = parseArgs();
  if (args.help) {
    usageAndExit([
      "Usage: yarn script:craft --item 0|1|2|3 [--url RPC_URL] [--wallet PATH]",
      "Crafts one item NFT for the current wallet.",
    ]);
  }

  const rawItem =
    typeof args.item === "string"
      ? args.item
      : typeof args["item-type"] === "string"
      ? args["item-type"]
      : undefined;
  if (!rawItem) {
    throw new Error("Missing required argument --item");
  }

  const itemType = parseItemType(rawItem);
  const provider = loadProvider(args);
  await assertRpcAvailable(provider);
  const programs = loadPrograms(provider);
  const { address: gameConfig, account } = await fetchGameConfig(programs);
  const resourceAccounts = await ensureResourceAccounts(
    provider,
    account.resourceMints,
    provider.wallet.publicKey
  );
  const itemMint = Keypair.generate();
  const itemMetadata = getItemMetadataPda(
    itemMint.publicKey,
    programs.itemNft.programId
  );
  const ownerItemTokenAccount = getAssociatedTokenAddressSync(
    itemMint.publicKey,
    provider.wallet.publicKey
  );
  const metadata = getMetadataPda(itemMint.publicKey);
  const masterEdition = getMasterEditionPda(itemMint.publicKey);

  await allowAlreadyProcessed(
    programs.crafting.methods
      .craftItem(itemType)
      .preInstructions([
        anchor.web3.ComputeBudgetProgram.setComputeUnitLimit({
          units: 400_000,
        }),
      ])
      .accountsStrict({
        owner: provider.wallet.publicKey,
        gameConfig,
        itemNftProgram: programs.itemNft.programId,
        itemMetadata,
        itemMint: itemMint.publicKey,
        ownerItemTokenAccount,
        metadata,
        masterEdition,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
        itemTokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: anchor.utils.token.ASSOCIATED_PROGRAM_ID,
        tokenMetadataProgram: TOKEN_METADATA_PROGRAM_ID,
        systemProgram: anchor.web3.SystemProgram.programId,
        rent: anchor.web3.SYSVAR_RENT_PUBKEY,
      })
      .remainingAccounts(
        resourceRemainingAccounts(account.resourceMints, resourceAccounts)
      )
      .signers([itemMint])
      .rpc()
  );

  console.log("Craft complete.");
  printKeyValue("Item", ITEM_NAMES[itemType]);
  printKeyValue("ItemMint", itemMint.publicKey.toBase58());
  printKeyValue("ItemMetadata", itemMetadata.toBase58());
  printKeyValue("OwnerItemTokenAccount", ownerItemTokenAccount.toBase58());
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
