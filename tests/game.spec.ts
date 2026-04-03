import * as anchor from "@coral-xyz/anchor";
import { BN, Program, web3 } from "@coral-xyz/anchor";
import { expect } from "chai";
import {
  ASSOCIATED_TOKEN_PROGRAM_ID,
  getAccount,
  getMetadataPointerState,
  getMint,
  getOrCreateAssociatedTokenAccount,
  getTokenMetadata,
  TOKEN_2022_PROGRAM_ID,
  TOKEN_PROGRAM_ID,
  transferChecked,
} from "@solana/spl-token";

import {
  ITEM_PRICES,
  PROGRAM_IDS,
  RESOURCE_SYMBOLS,
  craftingAuthorityPda,
  expectFailure,
  gameConfigPda,
  itemAta,
  itemAuthorityPda,
  itemMetadataPda,
  listingPda,
  magicAuthorityPda,
  magicMintPda,
  marketplaceAuthorityPda,
  marketplaceItemVaultAta,
  masterEditionPda,
  metadataPda,
  playerPda,
  resourceAta,
  resourceAuthorityPda,
  resourceMintPda,
  resourceRemainingAccounts,
  rewardAta,
  searchAuthorityPda,
  TOKEN_METADATA_PROGRAM_ID,
} from "./helpers/game";

const { Keypair, LAMPORTS_PER_SOL, SystemProgram } = web3;

const SABER_RECIPE = [1, 3, 0, 1, 0, 0];
const DOUBLE_SABER_RECIPE = [2, 6, 0, 2, 0, 0];

describe("solana game", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const payer = (provider.wallet as anchor.Wallet & { payer: web3.Keypair }).payer;
  const resourceManager = anchor.workspace.ResourceManager as Program;
  const itemNft = anchor.workspace.ItemNft as Program;
  const crafting = anchor.workspace.Crafting as Program;
  const search = anchor.workspace.Search as Program;
  const marketplace = anchor.workspace.Marketplace as Program;
  const magicToken = anchor.workspace.MagicToken as Program;

  const gameConfig = gameConfigPda();
  const resourceAuthority = resourceAuthorityPda();
  const searchAuthority = searchAuthorityPda();
  const craftingAuthority = craftingAuthorityPda();
  const itemAuthority = itemAuthorityPda();
  const marketplaceAuthority = marketplaceAuthorityPda();
  const magicAuthority = magicAuthorityPda();
  const magicMint = magicMintPda();
  const resourceMints = Array.from({ length: 6 }, (_, index) => resourceMintPda(index));

  const alice = Keypair.generate();
  const bob = Keypair.generate();
  const charlie = Keypair.generate();

  let firstItemMint: web3.PublicKey;
  let secondItemMint: web3.PublicKey;
  let craftLookupTable: web3.AddressLookupTableAccount;

  const itemMetadataAccount = (itemNft.account as Record<string, any>).itemMetadata;
  const listingAccount = (marketplace.account as Record<string, any>).listing;

  async function fundUser(user: web3.Keypair): Promise<void> {
    await sendLegacyTransaction(
      payer,
      [
        SystemProgram.transfer({
          fromPubkey: payer.publicKey,
          toPubkey: user.publicKey,
          lamports: 2 * LAMPORTS_PER_SOL,
        }),
      ],
      [],
    );
  }

  async function withBlockhashRetry<T>(callback: () => Promise<T>): Promise<T> {
    let lastError: unknown;

    for (let attempt = 0; attempt < 3; attempt += 1) {
      try {
        return await callback();
      } catch (error) {
        const message =
          error instanceof Error ? error.message : JSON.stringify(error);
        if (!message.includes("Blockhash not found")) {
          throw error;
        }
        lastError = error;
      }
    }

    throw lastError;
  }

  async function sendLegacyTransaction(
    payerSigner: web3.Keypair,
    instructions: web3.TransactionInstruction[],
    signers: web3.Signer[],
  ): Promise<string> {
    return withBlockhashRetry(async () => {
      const latest = await provider.connection.getLatestBlockhash("confirmed");
      const transaction = new web3.Transaction({
        feePayer: payerSigner.publicKey,
        blockhash: latest.blockhash,
        lastValidBlockHeight: latest.lastValidBlockHeight,
      }).add(...instructions);

      const uniqueSigners = [
        payerSigner,
        ...signers.filter(
          (signer) => !signer.publicKey.equals(payerSigner.publicKey),
        ),
      ];
      transaction.sign(...uniqueSigners);

      const signature = await provider.connection.sendRawTransaction(
        transaction.serialize(),
        {
          preflightCommitment: "confirmed",
        },
      );
      await provider.connection.confirmTransaction(
        {
          signature,
          ...latest,
        },
        "confirmed",
      );

      return signature;
    });
  }

  async function createLookupTable(
    addresses: web3.PublicKey[],
  ): Promise<web3.AddressLookupTableAccount> {
    const currentSlot = await provider.connection.getSlot("processed");
    const recentSlot = Math.max(currentSlot - 1, 0);
    const [createIx, lookupTableAddress] =
      web3.AddressLookupTableProgram.createLookupTable({
        authority: payer.publicKey,
        payer: payer.publicKey,
        recentSlot,
      });

    await sendLegacyTransaction(payer, [createIx], []);

    for (let index = 0; index < addresses.length; index += 20) {
      const extendIx = web3.AddressLookupTableProgram.extendLookupTable({
        authority: payer.publicKey,
        payer: payer.publicKey,
        lookupTable: lookupTableAddress,
        addresses: addresses.slice(index, index + 20),
      });

      await sendLegacyTransaction(payer, [extendIx], []);
    }

    const lookupTable = (
      await provider.connection.getAddressLookupTable(lookupTableAddress)
    ).value;
    if (!lookupTable) {
      throw new Error("Failed to load the craft lookup table.");
    }

    return lookupTable;
  }

  async function sendVersionedTransaction(
    payerSigner: web3.Keypair,
    instructions: web3.TransactionInstruction[],
    signers: web3.Signer[],
    lookupTables: web3.AddressLookupTableAccount[],
  ): Promise<string> {
    return withBlockhashRetry(async () => {
      const latest = await provider.connection.getLatestBlockhash("confirmed");
      const message = new web3.TransactionMessage({
        payerKey: payerSigner.publicKey,
        recentBlockhash: latest.blockhash,
        instructions,
      }).compileToV0Message(lookupTables);

      const transaction = new web3.VersionedTransaction(message);
      transaction.sign(signers);

      const signature = await provider.connection.sendTransaction(transaction, {
        preflightCommitment: "confirmed",
      });
      await provider.connection.confirmTransaction(
        {
          signature,
          ...latest,
        },
        "confirmed",
      );

      return signature;
    });
  }

  async function ensureResourceAccounts(owner: web3.PublicKey): Promise<void> {
    await Promise.all(
      resourceMints.map((mint) =>
        getOrCreateAssociatedTokenAccount(
          provider.connection,
          payer,
          mint,
          owner,
          false,
          undefined,
          undefined,
          TOKEN_2022_PROGRAM_ID,
        ),
      ),
    );
  }

  async function ensureRewardAccount(owner: web3.PublicKey): Promise<void> {
    await getOrCreateAssociatedTokenAccount(
      provider.connection,
      payer,
      magicMint,
      owner,
      false,
      undefined,
      undefined,
      TOKEN_2022_PROGRAM_ID,
    );
  }

  async function bootstrapPlayer(user: web3.Keypair): Promise<void> {
    await fundUser(user);
    await ensureResourceAccounts(user.publicKey);
    await search.methods
      .initPlayer()
      .accounts({
        user: user.publicKey,
        player: playerPda(user.publicKey),
        systemProgram: SystemProgram.programId,
      })
      .signers([user])
      .rpc();
  }

  async function searchOnce(user: web3.Keypair): Promise<string> {
    return search.methods
      .searchResources()
      .accounts({
        user: user.publicKey,
        player: playerPda(user.publicKey),
        gameConfig,
        searchAuthority,
        resourceAuthority,
        resourceManagerProgram: PROGRAM_IDS.resourceManager,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
      })
      .remainingAccounts(resourceRemainingAccounts(user.publicKey, resourceMints))
      .signers([user])
      .rpc();
  }

  async function resourceBalances(owner: web3.PublicKey): Promise<bigint[]> {
    return Promise.all(
      resourceMints.map(async (mint) => {
        const account = await getAccount(
          provider.connection,
          resourceAta(owner, mint),
          undefined,
          TOKEN_2022_PROGRAM_ID,
        );
        return account.amount;
      }),
    );
  }

  async function transferCollectedResources(
    sourceOwner: web3.Keypair,
    destinationOwner: web3.PublicKey,
  ): Promise<void> {
    for (const mint of resourceMints) {
      const sourceAta = resourceAta(sourceOwner.publicKey, mint);
      const sourceAccount = await getAccount(
        provider.connection,
        sourceAta,
        undefined,
        TOKEN_2022_PROGRAM_ID,
      );

      if (sourceAccount.amount === 0n) {
        continue;
      }

      await transferChecked(
        provider.connection,
        payer,
        sourceAta,
        mint,
        resourceAta(destinationOwner, mint),
        sourceOwner,
        sourceAccount.amount,
        0,
        [],
        undefined,
        TOKEN_2022_PROGRAM_ID,
      );
    }
  }

  async function collectResources(
    destinationOwner: web3.PublicKey,
    requiredBalances: number[],
  ): Promise<void> {
    for (let attempt = 0; attempt < 30; attempt += 1) {
      const balances = await resourceBalances(destinationOwner);
      const satisfied = balances.every(
        (balance, index) => balance >= BigInt(requiredBalances[index]),
      );
      if (satisfied) {
        return;
      }

      const collector = Keypair.generate();
      await bootstrapPlayer(collector);
      await searchOnce(collector);
      await transferCollectedResources(collector, destinationOwner);
    }

    throw new Error("Unable to collect the required resources from searchers.");
  }

  async function craftItemFor(
    user: web3.Keypair,
    itemType: number,
  ): Promise<web3.PublicKey> {
    const itemMint = Keypair.generate();

    const transaction = await crafting.methods
      .craftItem(itemType)
      .preInstructions([
        web3.ComputeBudgetProgram.setComputeUnitLimit({ units: 500_000 }),
      ])
      .accounts({
        user: user.publicKey,
        gameConfig,
        craftingAuthority,
        resourceManagerProgram: PROGRAM_IDS.resourceManager,
        itemNftProgram: PROGRAM_IDS.itemNft,
        itemAuthority,
        itemMint: itemMint.publicKey,
        itemTokenAccount: itemAta(user.publicKey, itemMint.publicKey),
        itemMetadata: itemMetadataPda(itemMint.publicKey),
        metadata: metadataPda(itemMint.publicKey),
        masterEdition: masterEditionPda(itemMint.publicKey),
        tokenMetadataProgram: TOKEN_METADATA_PROGRAM_ID,
        itemTokenProgram: TOKEN_PROGRAM_ID,
        resourceTokenProgram: TOKEN_2022_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
        rent: web3.SYSVAR_RENT_PUBKEY,
      })
      .remainingAccounts(resourceRemainingAccounts(user.publicKey, resourceMints))
      .signers([user, itemMint])
      .transaction();

    await sendVersionedTransaction(
      user,
      transaction.instructions,
      [user, itemMint],
      [craftLookupTable],
    );

    return itemMint.publicKey;
  }

  async function transferItemBetweenPlayers(
    owner: web3.Keypair,
    recipient: web3.Keypair,
    itemMint: web3.PublicKey,
  ): Promise<void> {
    await itemNft.methods
      .transferItem()
      .accounts({
        owner: owner.publicKey,
        recipient: recipient.publicKey,
        itemMetadata: itemMetadataPda(itemMint),
        itemMint,
        ownerItemAccount: itemAta(owner.publicKey, itemMint),
        recipientItemAccount: itemAta(recipient.publicKey, itemMint),
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([owner])
      .rpc();
  }

  async function sellItemToMarketplace(
    user: web3.Keypair,
    itemMint: web3.PublicKey,
  ): Promise<void> {
    await marketplace.methods
      .sellItem()
      .preInstructions([
        web3.ComputeBudgetProgram.setComputeUnitLimit({ units: 400_000 }),
      ])
      .accounts({
        user: user.publicKey,
        gameConfig,
        itemMetadata: itemMetadataPda(itemMint),
        itemMint,
        userItemAccount: itemAta(user.publicKey, itemMint),
        marketplaceAuthority,
        itemNftProgram: PROGRAM_IDS.itemNft,
        magicTokenProgram: PROGRAM_IDS.magicToken,
        magicAuthority,
        magicTokenMint: magicMint,
        userRewardAccount: rewardAta(user.publicKey, magicMint),
        nftTokenProgram: TOKEN_PROGRAM_ID,
        rewardTokenProgram: TOKEN_2022_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([user])
      .rpc();
  }

  async function listItemForSale(
    user: web3.Keypair,
    itemMint: web3.PublicKey,
  ): Promise<void> {
    await marketplace.methods
      .listItem()
      .accounts({
        user: user.publicKey,
        gameConfig,
        itemMetadata: itemMetadataPda(itemMint),
        itemMint,
        userItemAccount: itemAta(user.publicKey, itemMint),
        listing: listingPda(itemMint),
        marketplaceAuthority,
        vaultItemAccount: marketplaceItemVaultAta(itemMint),
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([user])
      .rpc();
  }

  async function purchaseListedItem(
    buyer: web3.Keypair,
    seller: web3.Keypair,
    itemMint: web3.PublicKey,
  ): Promise<void> {
    await marketplace.methods
      .purchaseItem()
      .preInstructions([
        web3.ComputeBudgetProgram.setComputeUnitLimit({ units: 400_000 }),
      ])
      .accounts({
        buyer: buyer.publicKey,
        seller: seller.publicKey,
        gameConfig,
        listing: listingPda(itemMint),
        itemMetadata: itemMetadataPda(itemMint),
        itemMint,
        vaultItemAccount: marketplaceItemVaultAta(itemMint),
        buyerItemAccount: itemAta(buyer.publicKey, itemMint),
        marketplaceAuthority,
        itemNftProgram: PROGRAM_IDS.itemNft,
        magicTokenMint: magicMint,
        buyerRewardAccount: rewardAta(buyer.publicKey, magicMint),
        sellerRewardAccount: rewardAta(seller.publicKey, magicMint),
        nftTokenProgram: TOKEN_PROGRAM_ID,
        rewardTokenProgram: TOKEN_2022_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([buyer])
      .rpc();
  }

  before(async () => {
    await magicToken.methods
      .initializeMagicToken()
      .accounts({
        admin: payer.publicKey,
        magicAuthority,
        magicTokenMint: magicMint,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    await resourceManager.methods
      .initializeGame(ITEM_PRICES.map((price) => new BN(price)))
      .accounts({
        admin: payer.publicKey,
        gameConfig,
        resourceAuthority,
        woodMint: resourceMints[0],
        ironMint: resourceMints[1],
        goldMint: resourceMints[2],
        leatherMint: resourceMints[3],
        stoneMint: resourceMints[4],
        diamondMint: resourceMints[5],
        magicTokenMint: magicMint,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    await Promise.all([
      bootstrapPlayer(alice),
      bootstrapPlayer(bob),
      bootstrapPlayer(charlie),
    ]);

    await ensureRewardAccount(bob.publicKey);

    craftLookupTable = await createLookupTable([
      gameConfig,
      craftingAuthority,
      PROGRAM_IDS.resourceManager,
      PROGRAM_IDS.itemNft,
      itemAuthority,
      TOKEN_METADATA_PROGRAM_ID,
      TOKEN_PROGRAM_ID,
      TOKEN_2022_PROGRAM_ID,
      ASSOCIATED_TOKEN_PROGRAM_ID,
      SystemProgram.programId,
      web3.SYSVAR_RENT_PUBKEY,
      ...resourceMints,
      ...[alice.publicKey, bob.publicKey, charlie.publicKey].flatMap((owner) =>
        resourceMints.map((mint) => resourceAta(owner, mint)),
      ),
    ]);
  });

  it("initializes Token-2022 resource mints with MetadataPointer and official metadata", async () => {
    for (const [index, mint] of resourceMints.entries()) {
      const mintInfo = await getMint(
        provider.connection,
        mint,
        undefined,
        TOKEN_2022_PROGRAM_ID,
      );
      expect(mintInfo.decimals).to.equal(0);

      const metadataPointer = getMetadataPointerState(mintInfo);
      expect(metadataPointer?.authority?.toBase58()).to.equal(
        resourceAuthority.toBase58(),
      );
      expect(metadataPointer?.metadataAddress?.toBase58()).to.equal(
        mint.toBase58(),
      );

      const metadata = await getTokenMetadata(
        provider.connection,
        mint,
        undefined,
        TOKEN_2022_PROGRAM_ID,
      );
      expect(metadata?.name).to.equal(RESOURCE_SYMBOLS[index]);
      expect(metadata?.symbol).to.equal(RESOURCE_SYMBOLS[index]);
    }
  });

  it("rejects direct resource minting and direct MagicToken minting", async () => {
    await expectFailure(
      resourceManager.methods
        .mintResourceViaSearch(0, new BN(1))
        .accounts({
          gameConfig,
          searchAuthority,
          resourceAuthority,
          resourceMint: resourceMints[0],
          playerResourceAccount: resourceAta(alice.publicKey, resourceMints[0]),
          tokenProgram: TOKEN_2022_PROGRAM_ID,
        })
        .rpc(),
    );

    await expectFailure(
      magicToken.methods
        .mintRewardViaMarketplace(new BN(1))
        .accounts({
          marketplaceAuthority,
          magicAuthority,
          magicTokenMint: magicMint,
          destination: rewardAta(bob.publicKey, magicMint),
          tokenProgram: TOKEN_2022_PROGRAM_ID,
        })
        .rpc(),
    );
  });

  it("mints exactly three resources per search and enforces the 60 second cooldown", async () => {
    const before = await resourceBalances(alice.publicKey);

    await searchOnce(alice);

    const after = await resourceBalances(alice.publicKey);
    const minted = after.reduce(
      (sum, balance, index) => sum + (balance - before[index]),
      0n,
    );
    expect(minted).to.equal(3n);

    await expectFailure(searchOnce(alice), "Cooldown");
  });

  it("fails crafting when a player does not hold the official recipe inputs", async () => {
    const failedMint = Keypair.generate();
    await expectFailure(
      (async () => {
        const transaction = await crafting.methods
        .craftItem(0)
        .accounts({
          user: charlie.publicKey,
          gameConfig,
          craftingAuthority,
          resourceManagerProgram: PROGRAM_IDS.resourceManager,
          itemNftProgram: PROGRAM_IDS.itemNft,
          itemAuthority,
          itemMint: failedMint.publicKey,
          itemTokenAccount: itemAta(charlie.publicKey, failedMint.publicKey),
          itemMetadata: itemMetadataPda(failedMint.publicKey),
          metadata: metadataPda(failedMint.publicKey),
          masterEdition: masterEditionPda(failedMint.publicKey),
          tokenMetadataProgram: TOKEN_METADATA_PROGRAM_ID,
          itemTokenProgram: TOKEN_PROGRAM_ID,
          resourceTokenProgram: TOKEN_2022_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          systemProgram: SystemProgram.programId,
          rent: web3.SYSVAR_RENT_PUBKEY,
        })
        .remainingAccounts(resourceRemainingAccounts(charlie.publicKey, resourceMints))
        .signers([charlie, failedMint])
        .transaction();

        return sendVersionedTransaction(
          charlie,
          transaction.instructions,
          [charlie, failedMint],
          [craftLookupTable],
        );
      })(),
      "Insufficient",
    );
  });

  it("crafts a saber NFT and burns the exact official recipe amounts", async () => {
    await collectResources(alice.publicKey, DOUBLE_SABER_RECIPE);

    const before = await resourceBalances(alice.publicKey);
    firstItemMint = await craftItemFor(alice, 0);
    const after = await resourceBalances(alice.publicKey);

    expect(before[0] - after[0]).to.equal(BigInt(SABER_RECIPE[0]));
    expect(before[1] - after[1]).to.equal(BigInt(SABER_RECIPE[1]));
    expect(before[2] - after[2]).to.equal(BigInt(SABER_RECIPE[2]));
    expect(before[3] - after[3]).to.equal(BigInt(SABER_RECIPE[3]));
    expect(before[4] - after[4]).to.equal(BigInt(SABER_RECIPE[4]));
    expect(before[5] - after[5]).to.equal(BigInt(SABER_RECIPE[5]));

    const onChainMetadata = await itemMetadataAccount.fetch(itemMetadataPda(firstItemMint));
    expect(onChainMetadata.itemType).to.equal(0);
    expect(onChainMetadata.owner.toBase58()).to.equal(alice.publicKey.toBase58());
    expect(onChainMetadata.mint.toBase58()).to.equal(firstItemMint.toBase58());

    const aliceItemAccount = await getAccount(
      provider.connection,
      itemAta(alice.publicKey, firstItemMint),
      undefined,
      TOKEN_PROGRAM_ID,
    );
    expect(aliceItemAccount.amount).to.equal(1n);
  });

  it("blocks direct NFT burn and supports standard NFT transfer between players", async () => {
    await expectFailure(
      itemNft.methods
        .burnItemViaMarketplace()
        .accounts({
          user: alice.publicKey,
          marketplaceAuthority,
          itemMetadata: itemMetadataPda(firstItemMint),
          itemMint: firstItemMint,
          userItemAccount: itemAta(alice.publicKey, firstItemMint),
          tokenProgram: TOKEN_PROGRAM_ID,
        })
        .signers([alice])
        .rpc(),
    );

    await transferItemBetweenPlayers(alice, bob, firstItemMint);

    const bobItemAccount = await getAccount(
      provider.connection,
      itemAta(bob.publicKey, firstItemMint),
      undefined,
      TOKEN_PROGRAM_ID,
    );
    expect(bobItemAccount.amount).to.equal(1n);

    const transferredMetadata = await itemMetadataAccount.fetch(
      itemMetadataPda(firstItemMint),
    );
    expect(transferredMetadata.owner.toBase58()).to.equal(
      bob.publicKey.toBase58(),
    );
  });

  it("sells the transferred NFT for MagicToken through marketplace logic", async () => {
    await sellItemToMarketplace(bob, firstItemMint);

    const bobRewardAccount = await getAccount(
      provider.connection,
      rewardAta(bob.publicKey, magicMint),
      undefined,
      TOKEN_2022_PROGRAM_ID,
    );
    expect(bobRewardAccount.amount).to.equal(BigInt(ITEM_PRICES[0]));

    await expectFailure(
      itemMetadataAccount.fetch(itemMetadataPda(firstItemMint)) as Promise<unknown>,
    );
  });

  it("lists an NFT and lets another player purchase it for MagicToken", async () => {
    secondItemMint = await craftItemFor(alice, 0);
    await ensureRewardAccount(alice.publicKey);

    await listItemForSale(alice, secondItemMint);

    const bobRewardBefore = await getAccount(
      provider.connection,
      rewardAta(bob.publicKey, magicMint),
      undefined,
      TOKEN_2022_PROGRAM_ID,
    );
    const aliceRewardBefore = await getAccount(
      provider.connection,
      rewardAta(alice.publicKey, magicMint),
      undefined,
      TOKEN_2022_PROGRAM_ID,
    );

    await purchaseListedItem(bob, alice, secondItemMint);

    const bobRewardAfter = await getAccount(
      provider.connection,
      rewardAta(bob.publicKey, magicMint),
      undefined,
      TOKEN_2022_PROGRAM_ID,
    );
    const aliceRewardAfter = await getAccount(
      provider.connection,
      rewardAta(alice.publicKey, magicMint),
      undefined,
      TOKEN_2022_PROGRAM_ID,
    );
    expect(bobRewardBefore.amount - bobRewardAfter.amount).to.equal(
      BigInt(ITEM_PRICES[0]),
    );
    expect(aliceRewardAfter.amount - aliceRewardBefore.amount).to.equal(
      BigInt(ITEM_PRICES[0]),
    );

    const bobPurchasedItemAccount = await getAccount(
      provider.connection,
      itemAta(bob.publicKey, secondItemMint),
      undefined,
      TOKEN_PROGRAM_ID,
    );
    expect(bobPurchasedItemAccount.amount).to.equal(1n);

    const purchasedMetadata = await itemMetadataAccount.fetch(
      itemMetadataPda(secondItemMint),
    );
    expect(purchasedMetadata.owner.toBase58()).to.equal(
      bob.publicKey.toBase58(),
    );

    await expectFailure(
      listingAccount.fetch(listingPda(secondItemMint)) as Promise<unknown>,
    );
  });
});
