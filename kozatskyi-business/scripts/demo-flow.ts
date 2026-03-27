import * as anchor from "@coral-xyz/anchor";
import {
  getAssociatedTokenAddressSync,
  getAccount,
  transferChecked,
  TOKEN_2022_PROGRAM_ID,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";
import { Keypair } from "@solana/web3.js";

import {
  allowAlreadyProcessed,
  assertRpcAvailable,
  ensureResourceAccounts,
  ensureToken2022Ata,
  fetchBalances,
  fundWallet,
  getItemMetadataPda,
  getMarketplaceAuthorityPda,
  getMagicTokenAuthorityPda,
  getMasterEditionPda,
  getMetadataPda,
  initializeGameIfNeeded,
  initializePlayerForSigner,
  ITEM_NAMES,
  ITEM_RECIPES,
  loadPrograms,
  loadProvider,
  parseArgs,
  parseItemType,
  printKeyValue,
  resourceRemainingAccounts,
  TOKEN_METADATA_PROGRAM_ID,
  usageAndExit,
} from "./common";

type WalletWithPayer = anchor.Wallet & { payer: Keypair };

async function main() {
  const args = parseArgs();
  if (args.help) {
    usageAndExit([
      "Usage: yarn script:demo-flow [--item 0|1|2|3] [--url RPC_URL] [--wallet PATH]",
      "Runs local end-to-end flow: initialize game, gather recipe resources, craft NFT, sell NFT.",
    ]);
  }

  const rawItem = typeof args.item === "string" ? args.item : "0";
  const itemType = parseItemType(rawItem);
  const provider = loadProvider(args);
  await assertRpcAvailable(provider);
  const programs = loadPrograms(provider);
  const payer = provider.wallet as WalletWithPayer;
  const { address: gameConfig, account } = await initializeGameIfNeeded(
    provider,
    programs
  );

  const ownerResourceAccounts = await ensureResourceAccounts(
    provider,
    account.resourceMints,
    provider.wallet.publicKey
  );
  const recipe = ITEM_RECIPES[itemType];

  await gatherRecipeResources(
    provider,
    programs,
    gameConfig,
    account.resourceMints,
    ownerResourceAccounts,
    recipe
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
        resourceRemainingAccounts(account.resourceMints, ownerResourceAccounts)
      )
      .signers([itemMint])
      .rpc()
  );

  const ownerMagicTokenAccount = await ensureToken2022Ata(
    provider,
    account.magicTokenMint,
    provider.wallet.publicKey
  );
  const magicBefore = await fetchBalances(provider, [ownerMagicTokenAccount]);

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
        marketplaceAuthority: getMarketplaceAuthorityPda(
          programs.marketplace.programId
        ),
        gameConfig,
        itemNftProgram: programs.itemNft.programId,
        magicTokenProgram: programs.magicToken.programId,
        itemMetadata,
        itemMint: itemMint.publicKey,
        ownerItemTokenAccount,
        magicTokenAuthority: getMagicTokenAuthorityPda(
          programs.magicToken.programId
        ),
        magicTokenMint: account.magicTokenMint,
        ownerMagicTokenAccount,
        itemTokenProgram: TOKEN_PROGRAM_ID,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
      })
      .rpc()
  );

  const magicAfter = await fetchBalances(provider, [ownerMagicTokenAccount]);
  const ownerItemBalance = await getAccount(
    provider.connection,
    ownerItemTokenAccount
  );

  console.log("Demo flow complete.");
  printKeyValue("GameConfig", gameConfig.toBase58());
  printKeyValue("Item", ITEM_NAMES[itemType]);
  printKeyValue("ItemMint", itemMint.publicKey.toBase58());
  printKeyValue("ItemBalanceAfterSell", ownerItemBalance.amount.toString());
  printKeyValue(
    "MagicTokenReceived",
    (magicAfter[0].amount - magicBefore[0].amount).toString()
  );
  printKeyValue("MagicTokenBalance", magicAfter[0].amount.toString());
}

async function gatherRecipeResources(
  provider: anchor.AnchorProvider,
  programs: ReturnType<typeof loadPrograms>,
  gameConfig: anchor.web3.PublicKey,
  resourceMints: anchor.web3.PublicKey[],
  ownerResourceAccounts: anchor.web3.PublicKey[],
  recipe: number[]
) {
  const collected = new Array(recipe.length).fill(0);

  for (let attempt = 0; attempt < 24; attempt += 1) {
    if (recipe.every((amount, index) => collected[index] >= amount)) {
      return;
    }

    const searcher = Keypair.generate();
    await fundWallet(provider, searcher.publicKey, 2_000_000_000);
    const player = await initializePlayerForSigner(
      programs,
      provider,
      searcher
    );
    const searcherAccounts = await ensureResourceAccounts(
      provider,
      resourceMints,
      searcher.publicKey
    );

    await allowAlreadyProcessed(
      programs.search.methods
        .searchResources()
        .accountsStrict({
          owner: searcher.publicKey,
          player,
          gameConfig,
          resourceManagerProgram: programs.resourceManager.programId,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
        })
        .remainingAccounts(
          resourceRemainingAccounts(resourceMints, searcherAccounts)
        )
        .signers([searcher])
        .rpc()
    );

    const balances = await Promise.all(
      searcherAccounts.map((account) =>
        getAccount(
          provider.connection,
          account,
          undefined,
          TOKEN_2022_PROGRAM_ID
        )
      )
    );

    for (let index = 0; index < balances.length; index += 1) {
      if (recipe[index] === 0 || collected[index] >= recipe[index]) {
        continue;
      }

      const needed = BigInt(recipe[index] - collected[index]);
      const available = balances[index].amount;
      const transferAmount = available < needed ? available : needed;
      if (transferAmount === 0n) {
        continue;
      }

      await transferChecked(
        provider.connection,
        searcher,
        searcherAccounts[index],
        resourceMints[index],
        ownerResourceAccounts[index],
        searcher.publicKey,
        Number(transferAmount),
        0,
        undefined,
        undefined,
        TOKEN_2022_PROGRAM_ID
      );

      collected[index] += Number(transferAmount);
    }
  }

  throw new Error("Failed to gather enough resources for the selected item.");
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
