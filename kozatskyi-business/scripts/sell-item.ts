import * as anchor from "@coral-xyz/anchor";
import { PublicKey } from "@solana/web3.js";
import {
  getAssociatedTokenAddressSync,
  TOKEN_2022_PROGRAM_ID,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";

import {
  allowAlreadyProcessed,
  assertRpcAvailable,
  ensureToken2022Ata,
  fetchBalances,
  fetchGameConfig,
  getItemMetadataPda,
  getMarketplaceAuthorityPda,
  getMagicTokenAuthorityPda,
  ITEM_NAMES,
  loadPrograms,
  loadProvider,
  parseArgs,
  printKeyValue,
  requireStringArg,
  usageAndExit,
} from "./common";

async function main() {
  const args = parseArgs();
  if (args.help) {
    usageAndExit([
      "Usage: yarn script:sell-item --mint ITEM_MINT [--url RPC_URL] [--wallet PATH]",
      "Sells a crafted item NFT for fixed-price MagicToken.",
    ]);
  }

  const provider = loadProvider(args);
  await assertRpcAvailable(provider);
  const programs = loadPrograms(provider);
  const itemMint = new PublicKey(requireStringArg(args, "mint"));
  const itemMetadata = getItemMetadataPda(itemMint, programs.itemNft.programId);
  const itemAccount = await programs.itemNft.account.itemMetadata.fetch(
    itemMetadata
  );
  const ownerItemTokenAccount = getAssociatedTokenAddressSync(
    itemMint,
    provider.wallet.publicKey
  );
  const { address: gameConfig, account } = await fetchGameConfig(programs);
  const ownerMagicTokenAccount = await ensureToken2022Ata(
    provider,
    account.magicTokenMint,
    provider.wallet.publicKey
  );
  const magicBefore = await fetchBalances(provider, [ownerMagicTokenAccount]);
  const marketplaceAuthority = getMarketplaceAuthorityPda(
    programs.marketplace.programId
  );
  const magicTokenAuthority = getMagicTokenAuthorityPda(
    programs.magicToken.programId
  );

  await allowAlreadyProcessed(
    programs.marketplace.methods
      .sellItem()
      .preInstructions([
        anchor.web3.ComputeBudgetProgram.setComputeUnitLimit({
          units: 250_000,
        }),
      ])
      .accountsStrict({
        owner: provider.wallet.publicKey,
        marketplaceAuthority,
        gameConfig,
        itemNftProgram: programs.itemNft.programId,
        magicTokenProgram: programs.magicToken.programId,
        itemMetadata,
        itemMint,
        ownerItemTokenAccount,
        magicTokenAuthority,
        magicTokenMint: account.magicTokenMint,
        ownerMagicTokenAccount,
        itemTokenProgram: TOKEN_PROGRAM_ID,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
      })
      .rpc()
  );

  const magicAfter = await fetchBalances(provider, [ownerMagicTokenAccount]);
  const itemType = itemAccount.itemType;

  console.log("Item sold.");
  printKeyValue("Item", ITEM_NAMES[itemType]);
  printKeyValue("ItemMint", itemMint.toBase58());
  printKeyValue(
    "MagicTokenReceived",
    (magicAfter[0].amount - magicBefore[0].amount).toString()
  );
  printKeyValue("MagicTokenBalance", magicAfter[0].amount.toString());
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
