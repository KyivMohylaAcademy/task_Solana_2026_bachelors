import { assert } from "chai";
import {
  ASSOCIATED_TOKEN_PROGRAM_ID,
  TOKEN_2022_PROGRAM_ID,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";
import { Keypair, SystemProgram, SYSVAR_RENT_PUBKEY } from "@solana/web3.js";

import {
  HIGH_COMPUTE_LIMIT,
  MPL_TOKEN_METADATA_PROGRAM_ID,
  RECIPES,
  RESOURCE_NAMES,
  SYSVAR_INSTRUCTIONS_PUBKEY,
  adminKeypair,
  airdrop,
  bn,
  craftItem,
  ensureGameInitialized,
  ensureResourceAtas,
  expectError,
  findItemMetadataPDA,
  findMasterEditionAddress,
  findMetadataAddress,
  gatherResourcesForRecipe,
  getPrograms,
  getProvider,
  getResourceBalances,
  getTokenBalance,
  getAta,
  hasRecipeBalances,
  withoutProviderSigner,
} from "./helpers/utils";
import { ComputeBudgetProgram } from "@solana/web3.js";

describe("3. Crafting", () => {
  const provider = getProvider();
  const programs = getPrograms();
  const admin = adminKeypair(provider);

  async function buildCraftAttempt(owner: Keypair, itemType: number) {
    const addresses = await ensureGameInitialized(provider, programs);
    const resourceAtas = await ensureResourceAtas(provider, owner, addresses);
    const nftMint = Keypair.generate();
    const nftTokenAccount = getAta(nftMint.publicKey, owner.publicKey);
    const [itemMetadata] = findItemMetadataPDA(nftMint.publicKey, programs.itemNft.programId);
    const metadataAccount = findMetadataAddress(nftMint.publicKey);
    const masterEdition = findMasterEditionAddress(nftMint.publicKey);

    return programs.crafting.methods
      .craftItem(itemType)
      .preInstructions([
        ComputeBudgetProgram.setComputeUnitLimit({ units: HIGH_COMPUTE_LIMIT }),
      ])
      .accounts({
        owner: owner.publicKey,
        gameConfig: addresses.gameConfig,
        craftingAuthority: addresses.craftingAuthority,
        nftAuthority: addresses.nftAuthority,
        resourceManagerProgram: programs.resourceManager.programId,
        itemNftProgram: programs.itemNft.programId,
        token2022Program: TOKEN_2022_PROGRAM_ID,
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        mplTokenMetadataProgram: MPL_TOKEN_METADATA_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
        rent: SYSVAR_RENT_PUBKEY,
      })
      .remainingAccounts([
        ...addresses.resourceMints.map((mint) => ({
          pubkey: mint,
          isSigner: false,
          isWritable: true,
        })),
        ...resourceAtas.map((ata) => ({
          pubkey: ata,
          isSigner: false,
          isWritable: true,
        })),
        { pubkey: nftMint.publicKey, isSigner: true, isWritable: true },
        { pubkey: nftTokenAccount, isSigner: false, isWritable: true },
        { pubkey: itemMetadata, isSigner: false, isWritable: true },
        { pubkey: metadataAccount, isSigner: false, isWritable: true },
        { pubkey: masterEdition, isSigner: false, isWritable: true },
      ])
      .signers(withoutProviderSigner(provider, [owner, nftMint]));
  }

  it("rejects direct resource burning outside the crafting CPI path", async () => {
    const addresses = await ensureGameInitialized(provider, programs);
    const resourceAtas = await ensureResourceAtas(provider, admin, addresses);

    await expectError(
      programs.resourceManager.methods
        .burnResource(0, bn(1))
        .accounts({
          owner: admin.publicKey,
          gameConfig: addresses.gameConfig,
          resourceMint: addresses.resourceMints[0],
          tokenAccount: resourceAtas[0],
          craftingAuthority: addresses.craftingAuthority,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
        })
        .rpc(),
      ["Unauthorized caller", "Signature verification failed"]
    );
  });

  it("rejects direct NFT minting outside the crafting CPI path", async () => {
    const addresses = await ensureGameInitialized(provider, programs);
    const nftMint = Keypair.generate();
    const nftTokenAccount = getAta(nftMint.publicKey, admin.publicKey);
    const [itemMetadata] = findItemMetadataPDA(nftMint.publicKey, programs.itemNft.programId);
    const metadataAccount = findMetadataAddress(nftMint.publicKey);
    const masterEdition = findMasterEditionAddress(nftMint.publicKey);

    await expectError(
      programs.itemNft.methods
        .mintItem(0)
        .accounts({
          payer: admin.publicKey,
          owner: admin.publicKey,
          craftingAuthority: addresses.craftingAuthority,
          nftMint: nftMint.publicKey,
          nftTokenAccount,
          nftAuthority: addresses.nftAuthority,
          itemMetadata,
          metadataAccount,
          masterEdition,
          mplTokenMetadataProgram: MPL_TOKEN_METADATA_PROGRAM_ID,
          tokenProgram: TOKEN_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          systemProgram: SystemProgram.programId,
          rent: SYSVAR_RENT_PUBKEY,
        })
        .signers([nftMint])
        .rpc(),
      ["Unauthorized caller", "Signature verification failed"]
    );
  });

  it("crafts an NFT and burns the required resources", async () => {
    const addresses = await ensureGameInitialized(provider, programs);
    const recipe = RECIPES[0];
    await gatherResourcesForRecipe(provider, programs, admin, recipe);

    const balancesBefore = await getResourceBalances(provider, admin.publicKey, addresses);
    const crafted = await craftItem(provider, programs, admin, 0);
    const balancesAfter = await getResourceBalances(provider, admin.publicKey, addresses);

    const nftAmount = await getTokenBalance(provider.connection, crafted.tokenAccount, TOKEN_PROGRAM_ID);
    const itemMetadata = await programs.itemNft.account.itemMetadata.fetch(crafted.itemMetadata);

    assert.equal(nftAmount, 1);
    assert.equal(itemMetadata.itemType, 0);
    assert.equal(itemMetadata.owner.toBase58(), admin.publicKey.toBase58());
    assert.equal(itemMetadata.mint.toBase58(), crafted.mint.publicKey.toBase58());

    for (let index = 0; index < RESOURCE_NAMES.length; index += 1) {
      assert.equal(balancesBefore[index] - balancesAfter[index], recipe[index]);
    }
  });

  it("rejects invalid item types", async () => {
    await expectError((await buildCraftAttempt(admin, 99)).rpc(), "Invalid item type");
  });

  it("rejects crafting when the player lacks resources", async () => {
    const addresses = await ensureGameInitialized(provider, programs);
    const balances = await getResourceBalances(provider, admin.publicKey, addresses);
    const missingItemType = RECIPES.findIndex((recipe) => !hasRecipeBalances(balances, recipe));
    assert.notEqual(missingItemType, -1, "expected at least one recipe to remain uncraftable");

    await expectError((await buildCraftAttempt(admin, missingItemType)).rpc(), "Insufficient resources");
  });
});
