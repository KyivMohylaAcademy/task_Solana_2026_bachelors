import * as anchor from "@coral-xyz/anchor";
import { BN, web3 } from "@coral-xyz/anchor";
import { expect } from "chai";
import {
  ASSOCIATED_TOKEN_PROGRAM_ID,
  TOKEN_2022_PROGRAM_ID,
  TOKEN_PROGRAM_ID,
  createAssociatedTokenAccountIdempotentInstruction,
  createMint,
  getAccount,
  getAssociatedTokenAddressSync,
  transferChecked,
} from "@solana/spl-token";

const SYSTEM_PROGRAM = web3.SystemProgram.programId;
const RENT_SYSVAR = web3.SYSVAR_RENT_PUBKEY;
const METADATA_PROGRAM_ID = new web3.PublicKey(
  "metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s",
);
const SABRE_RECIPE = [1, 3, 0, 1, 0, 0];

type CraftedItem = {
  mint: web3.Keypair;
  itemMetadata: web3.PublicKey;
  ownerNftAta: web3.PublicKey;
  masterEditionAccount: web3.PublicKey;
};

describe("kozatskyi-business", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const sellerSigner = (provider.wallet as any).payer as web3.Keypair;
  const seller = provider.wallet.publicKey;
  const buyer = web3.Keypair.generate();

  const resourceManager: any = anchor.workspace.ResourceManager;
  const itemNft: any = anchor.workspace.ItemNft;
  const magicToken: any = anchor.workspace.MagicToken;
  const search: any = anchor.workspace.Search;
  const crafting: any = anchor.workspace.Crafting;
  const marketplace: any = anchor.workspace.Marketplace;

  const initialPrices = [
    new BN(100),
    new BN(200),
    new BN(300),
    new BN(400),
  ] as const;
  const updatedPrices = [
    new BN(150),
    new BN(250),
    new BN(350),
    new BN(450),
  ] as const;
  let activePrices: readonly BN[] = initialPrices;

  const [gameConfig] = web3.PublicKey.findProgramAddressSync(
    [Buffer.from("game-config")],
    resourceManager.programId,
  );
  const [searchAuthority] = web3.PublicKey.findProgramAddressSync(
    [Buffer.from("search-authority")],
    search.programId,
  );
  const [craftingAuthority] = web3.PublicKey.findProgramAddressSync(
    [Buffer.from("crafting-authority")],
    crafting.programId,
  );
  const [marketplaceAuthority] = web3.PublicKey.findProgramAddressSync(
    [Buffer.from("marketplace-authority")],
    marketplace.programId,
  );
  const [resourceAuthority] = web3.PublicKey.findProgramAddressSync(
    [Buffer.from("resource-authority")],
    resourceManager.programId,
  );
  const [itemMintAuthority] = web3.PublicKey.findProgramAddressSync(
    [Buffer.from("item-mint-authority")],
    itemNft.programId,
  );
  const [magicMintAuthority] = web3.PublicKey.findProgramAddressSync(
    [Buffer.from("magic-mint-authority")],
    magicToken.programId,
  );
  const [sellerSearchPlayer] = web3.PublicKey.findProgramAddressSync(
    [Buffer.from("player"), seller.toBuffer()],
    search.programId,
  );

  const resourceMints: web3.PublicKey[] = [];
  let magicMint: web3.PublicKey;
  let sellerResourceAtas: web3.PublicKey[] = [];
  let sellerMagicAta: web3.PublicKey;
  let buyerMagicAta: web3.PublicKey;

  let burnedItem: CraftedItem;
  let tradedItem: CraftedItem;

  const toNumber = (value: BN | bigint | number): number =>
    typeof value === "number" ? value : Number(value.toString());

  const derivePlayerPda = (owner: web3.PublicKey): web3.PublicKey =>
    web3.PublicKey.findProgramAddressSync(
      [Buffer.from("player"), owner.toBuffer()],
      search.programId,
    )[0];

  const deriveItemMetadataPda = (mint: web3.PublicKey): web3.PublicKey =>
    web3.PublicKey.findProgramAddressSync(
      [Buffer.from("item-metadata"), mint.toBuffer()],
      itemNft.programId,
    )[0];

  const deriveMetadataPda = (mint: web3.PublicKey): web3.PublicKey =>
    web3.PublicKey.findProgramAddressSync(
      [
        Buffer.from("metadata"),
        METADATA_PROGRAM_ID.toBuffer(),
        mint.toBuffer(),
      ],
      METADATA_PROGRAM_ID,
    )[0];

  const deriveMasterEditionPda = (mint: web3.PublicKey): web3.PublicKey =>
    web3.PublicKey.findProgramAddressSync(
      [
        Buffer.from("metadata"),
        METADATA_PROGRAM_ID.toBuffer(),
        mint.toBuffer(),
        Buffer.from("edition"),
      ],
      METADATA_PROGRAM_ID,
    )[0];

  const hasEnoughForSabre = (amounts: number[]): boolean =>
    SABRE_RECIPE.every((required, idx) => amounts[idx] >= required);

  async function expectReject(promise: Promise<unknown>) {
    let failed = false;
    try {
      await promise;
    } catch {
      failed = true;
    }
    expect(failed).to.eq(true);
  }

  async function sendIxs(ixs: web3.TransactionInstruction[]) {
    const tx = new web3.Transaction().add(...ixs);
    await provider.sendAndConfirm(tx);
  }

  async function fund(
    user: web3.PublicKey,
    lamports = 0.2 * web3.LAMPORTS_PER_SOL,
  ) {
    await sendIxs([
      web3.SystemProgram.transfer({
        fromPubkey: seller,
        toPubkey: user,
        lamports,
      }),
    ]);
  }

  async function ensureAtas(
    owner: web3.PublicKey,
    mints: web3.PublicKey[],
    tokenProgramId: web3.PublicKey,
  ): Promise<web3.PublicKey[]> {
    const atas = mints.map((mint) =>
      getAssociatedTokenAddressSync(
        mint,
        owner,
        true,
        tokenProgramId,
        ASSOCIATED_TOKEN_PROGRAM_ID,
      ),
    );
    const ixs = atas.map((ata, index) =>
      createAssociatedTokenAccountIdempotentInstruction(
        seller,
        ata,
        owner,
        mints[index],
        tokenProgramId,
        ASSOCIATED_TOKEN_PROGRAM_ID,
      ),
    );
    await sendIxs(ixs);
    return atas;
  }

  async function readTokenAmount(
    tokenAccount: web3.PublicKey,
    tokenProgramId: web3.PublicKey,
  ): Promise<number> {
    const account = await getAccount(
      provider.connection,
      tokenAccount,
      undefined,
      tokenProgramId,
    );
    return Number(account.amount);
  }

  async function readResourceBalances(
    atas: web3.PublicKey[],
  ): Promise<number[]> {
    return Promise.all(
      atas.map((ata) => readTokenAmount(ata, TOKEN_2022_PROGRAM_ID)),
    );
  }

  function remainingAccountsForResourceOwner(
    ownerResourceAtas: web3.PublicKey[],
  ) {
    const mintMetas = resourceMints.map((mint) => ({
      pubkey: mint,
      isWritable: true,
      isSigner: false,
    }));
    const ataMetas = ownerResourceAtas.map((ata) => ({
      pubkey: ata,
      isWritable: true,
      isSigner: false,
    }));
    return [...mintMetas, ...ataMetas];
  }

  async function collectResourcesUntilSabreRecipe() {
    for (let attempt = 0; attempt < 30; attempt += 1) {
      const sellerBalances = await readResourceBalances(sellerResourceAtas);
      if (hasEnoughForSabre(sellerBalances)) {
        return;
      }

      const gatherer = web3.Keypair.generate();
      await fund(gatherer.publicKey, 0.1 * web3.LAMPORTS_PER_SOL);
      const gathererPlayer = derivePlayerPda(gatherer.publicKey);
      const gathererAtas = await ensureAtas(
        gatherer.publicKey,
        resourceMints,
        TOKEN_2022_PROGRAM_ID,
      );

      await search.methods
        .initPlayer()
        .accounts({
          player: gathererPlayer,
          owner: gatherer.publicKey,
          systemProgram: SYSTEM_PROGRAM,
        })
        .signers([gatherer])
        .rpc();

      await search.methods
        .searchResources()
        .accounts({
          player: gathererPlayer,
          owner: gatherer.publicKey,
          searchAuthority,
          resourceAuthority,
          gameConfig,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
          resourceManagerProgram: resourceManager.programId,
        })
        .remainingAccounts(remainingAccountsForResourceOwner(gathererAtas))
        .signers([gatherer])
        .rpc();

      const gatheredBalances = await readResourceBalances(gathererAtas);
      for (let resourceId = 0; resourceId < 6; resourceId += 1) {
        const amount = gatheredBalances[resourceId];
        if (amount === 0) {
          continue;
        }

        await resourceManager.methods
          .transferResource(resourceId, new BN(amount))
          .accounts({
            gameConfig,
            fromOwner: gatherer.publicKey,
            toOwner: seller,
            resourceMint: resourceMints[resourceId],
            fromOwnerResourceAta: gathererAtas[resourceId],
            toOwnerResourceAta: sellerResourceAtas[resourceId],
            tokenProgram: TOKEN_2022_PROGRAM_ID,
          })
          .signers([gatherer])
          .rpc();
      }
    }

    throw new Error("Could not gather enough resources for sabre recipe");
  }

  async function craftSabreForSeller(): Promise<CraftedItem> {
    const mint = web3.Keypair.generate();
    const itemMetadata = deriveItemMetadataPda(mint.publicKey);
    const ownerNftAta = getAssociatedTokenAddressSync(
      mint.publicKey,
      seller,
      false,
      TOKEN_PROGRAM_ID,
      ASSOCIATED_TOKEN_PROGRAM_ID,
    );
    const metadataAccount = deriveMetadataPda(mint.publicKey);
    const masterEditionAccount = deriveMasterEditionPda(mint.publicKey);

    await crafting.methods
      .craftItem(0, "https://example.com/items/sabre.json")
      .accounts({
        owner: seller,
        gameConfig,
        craftingAuthority,
        itemMintAuthority,
        itemMetadata,
        nftMint: mint.publicKey,
        ownerNftAta,
        metadataAccount,
        masterEditionAccount,
        tokenMetadataProgram: METADATA_PROGRAM_ID,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
        nftTokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        resourceManagerProgram: resourceManager.programId,
        itemNftProgram: itemNft.programId,
        systemProgram: SYSTEM_PROGRAM,
        rent: RENT_SYSVAR,
      })
      .remainingAccounts(remainingAccountsForResourceOwner(sellerResourceAtas))
      .signers([mint])
      .rpc();

    return {
      mint,
      itemMetadata,
      ownerNftAta,
      masterEditionAccount,
    };
  }

  before(async () => {
    await fund(buyer.publicKey, 0.5 * web3.LAMPORTS_PER_SOL);

    for (let i = 0; i < 6; i += 1) {
      const mint = await createMint(
        provider.connection,
        sellerSigner,
        resourceAuthority,
        null,
        0,
        undefined,
        undefined,
        TOKEN_2022_PROGRAM_ID,
      );
      resourceMints.push(mint);
    }

    magicMint = await createMint(
      provider.connection,
      sellerSigner,
      magicMintAuthority,
      null,
      0,
      undefined,
      undefined,
      TOKEN_2022_PROGRAM_ID,
    );

    sellerResourceAtas = await ensureAtas(
      seller,
      resourceMints,
      TOKEN_2022_PROGRAM_ID,
    );
    [sellerMagicAta] = await ensureAtas(
      seller,
      [magicMint],
      TOKEN_2022_PROGRAM_ID,
    );
    [buyerMagicAta] = await ensureAtas(
      buyer.publicKey,
      [magicMint],
      TOKEN_2022_PROGRAM_ID,
    );

    await resourceManager.methods
      .initializeGame(resourceMints, magicMint, initialPrices)
      .accounts({
        gameConfig,
        admin: seller,
        systemProgram: SYSTEM_PROGRAM,
      })
      .rpc();

    await search.methods
      .initPlayer()
      .accounts({
        player: sellerSearchPlayer,
        owner: seller,
        systemProgram: SYSTEM_PROGRAM,
      })
      .rpc();
  });

  it("allows admin to update prices and rejects non-admin updates", async () => {
    await resourceManager.methods
      .updateItemPrices(updatedPrices)
      .accounts({
        gameConfig,
        admin: seller,
      })
      .rpc();

    const config = await resourceManager.account.gameConfig.fetch(gameConfig);
    expect(config.itemPrices.map(toNumber)).to.deep.equal(
      updatedPrices.map(toNumber),
    );
    activePrices = updatedPrices;

    await expectReject(
      resourceManager.methods
        .updateItemPrices(initialPrices)
        .accounts({
          gameConfig,
          admin: buyer.publicKey,
        })
        .signers([buyer])
        .rpc(),
    );
  });

  it("rejects direct minting and burning in resource_manager", async () => {
    await expectReject(
      resourceManager.methods
        .mintResources([
          new BN(1),
          new BN(0),
          new BN(0),
          new BN(0),
          new BN(0),
          new BN(0),
        ])
        .accounts({
          gameConfig,
          owner: seller,
          callerAuthority: seller,
          resourceAuthority,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
        })
        .remainingAccounts(
          remainingAccountsForResourceOwner(sellerResourceAtas),
        )
        .rpc(),
    );

    await expectReject(
      resourceManager.methods
        .burnResources([
          new BN(1),
          new BN(0),
          new BN(0),
          new BN(0),
          new BN(0),
          new BN(0),
        ])
        .accounts({
          gameConfig,
          owner: seller,
          callerAuthority: seller,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
        })
        .remainingAccounts(
          remainingAccountsForResourceOwner(sellerResourceAtas),
        )
        .rpc(),
    );
  });

  it("enforces 60-second cooldown in search", async () => {
    const before = await readResourceBalances(sellerResourceAtas);

    await search.methods
      .searchResources()
      .accounts({
        player: sellerSearchPlayer,
        owner: seller,
        searchAuthority,
        resourceAuthority,
        gameConfig,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
        resourceManagerProgram: resourceManager.programId,
      })
      .remainingAccounts(remainingAccountsForResourceOwner(sellerResourceAtas))
      .rpc();

    const after = await readResourceBalances(sellerResourceAtas);
    const mintedTotal = after.reduce(
      (sum, value, idx) => sum + (value - before[idx]),
      0,
    );
    expect(mintedTotal).to.eq(3);

    await expectReject(
      search.methods
        .searchResources()
        .accounts({
          player: sellerSearchPlayer,
          owner: seller,
          searchAuthority,
          resourceAuthority,
          gameConfig,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
          resourceManagerProgram: resourceManager.programId,
        })
        .remainingAccounts(
          remainingAccountsForResourceOwner(sellerResourceAtas),
        )
        .rpc(),
    );
  });

  it("rejects direct item mint and crafts NFT by burning recipe resources", async () => {
    const fakeMint = web3.Keypair.generate();
    const fakeItemMetadata = deriveItemMetadataPda(fakeMint.publicKey);
    const fakeOwnerNftAta = getAssociatedTokenAddressSync(
      fakeMint.publicKey,
      seller,
      false,
      TOKEN_PROGRAM_ID,
      ASSOCIATED_TOKEN_PROGRAM_ID,
    );
    const fakeMetadata = deriveMetadataPda(fakeMint.publicKey);
    const fakeEdition = deriveMasterEditionPda(fakeMint.publicKey);

    await expectReject(
      itemNft.methods
        .mintItemViaCrafting(
          seller,
          0,
          "Fake",
          "FAKE",
          "https://example.com/fake.json",
        )
        .accounts({
          itemMetadata: fakeItemMetadata,
          nftMint: fakeMint.publicKey,
          ownerNftAta: fakeOwnerNftAta,
          metadataAccount: fakeMetadata,
          masterEditionAccount: fakeEdition,
          owner: seller,
          payer: seller,
          authority: seller,
          mintAuthority: itemMintAuthority,
          tokenMetadataProgram: METADATA_PROGRAM_ID,
          tokenProgram: TOKEN_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          systemProgram: SYSTEM_PROGRAM,
          rent: RENT_SYSVAR,
        })
        .signers([fakeMint])
        .rpc(),
    );

    await collectResourcesUntilSabreRecipe();
    const beforeCraft = await readResourceBalances(sellerResourceAtas);
    burnedItem = await craftSabreForSeller();

    const minted = await itemNft.account.itemMetadata.fetch(
      burnedItem.itemMetadata,
    );
    expect(minted.owner.toBase58()).to.eq(seller.toBase58());
    expect(minted.itemType).to.eq(0);
    const masterEditionInfo = await provider.connection.getAccountInfo(
      burnedItem.masterEditionAccount,
    );
    expect(masterEditionInfo).to.not.eq(null);

    const nftAmount = await readTokenAmount(
      burnedItem.ownerNftAta,
      TOKEN_PROGRAM_ID,
    );
    expect(nftAmount).to.eq(1);

    const afterCraft = await readResourceBalances(sellerResourceAtas);
    SABRE_RECIPE.forEach((required, index) => {
      expect(beforeCraft[index] - afterCraft[index]).to.eq(required);
    });
  });

  it("burns NFT in marketplace sale and mints MagicToken only via marketplace", async () => {
    await expectReject(
      itemNft.methods
        .burnForMarketplace()
        .accounts({
          itemMetadata: burnedItem.itemMetadata,
          owner: seller,
          authority: seller,
          nftMint: burnedItem.mint.publicKey,
          ownerNftAta: burnedItem.ownerNftAta,
          mintAuthority: itemMintAuthority,
          tokenProgram: TOKEN_PROGRAM_ID,
        })
        .rpc(),
    );

    await marketplace.methods
      .buyItem()
      .accounts({
        seller,
        buyer: buyer.publicKey,
        gameConfig,
        itemMetadata: burnedItem.itemMetadata,
        nftMint: burnedItem.mint.publicKey,
        sellerNftAta: burnedItem.ownerNftAta,
        marketplaceAuthority,
        itemMintAuthority,
        magicMint,
        sellerMagicAta,
        magicMintAuthority,
        itemNftProgram: itemNft.programId,
        magicTokenProgram: magicToken.programId,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
        nftTokenProgram: TOKEN_PROGRAM_ID,
      })
      .signers([buyer])
      .rpc();

    const sellerMagicBalance = await readTokenAmount(
      sellerMagicAta,
      TOKEN_2022_PROGRAM_ID,
    );
    expect(sellerMagicBalance).to.eq(toNumber(activePrices[0]));

    await expectReject(
      itemNft.account.itemMetadata.fetch(burnedItem.itemMetadata),
    );
    const closedNftAta = await provider.connection.getAccountInfo(
      burnedItem.ownerNftAta,
    );
    expect(closedNftAta).to.eq(null);

    await expectReject(
      magicToken.methods
        .mintFromMarketplace(new BN(1))
        .accounts({
          gameConfig,
          magicMint,
          sellerMagicAta,
          owner: seller,
          authority: seller,
          magicMintAuthority,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
        })
        .rpc(),
    );
  });

  it("trades item between players for MagicToken", async () => {
    await collectResourcesUntilSabreRecipe();
    tradedItem = await craftSabreForSeller();
    const tradePrice = toNumber(activePrices[0]);

    await transferChecked(
      provider.connection,
      sellerSigner,
      sellerMagicAta,
      magicMint,
      buyerMagicAta,
      seller,
      tradePrice,
      0,
      [],
      undefined,
      TOKEN_2022_PROGRAM_ID,
    );

    const sellerBefore = await readTokenAmount(
      sellerMagicAta,
      TOKEN_2022_PROGRAM_ID,
    );
    const buyerBefore = await readTokenAmount(
      buyerMagicAta,
      TOKEN_2022_PROGRAM_ID,
    );
    expect(buyerBefore).to.be.greaterThanOrEqual(tradePrice);

    const [buyerNftAta] = await ensureAtas(
      buyer.publicKey,
      [tradedItem.mint.publicKey],
      TOKEN_PROGRAM_ID,
    );

    await marketplace.methods
      .tradeItem()
      .accounts({
        seller,
        buyer: buyer.publicKey,
        gameConfig,
        itemMetadata: tradedItem.itemMetadata,
        nftMint: tradedItem.mint.publicKey,
        sellerNftAta: tradedItem.ownerNftAta,
        buyerNftAta,
        itemMintAuthority,
        magicMint,
        sellerMagicAta,
        buyerMagicAta,
        itemNftProgram: itemNft.programId,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
        nftTokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        systemProgram: SYSTEM_PROGRAM,
      })
      .signers([buyer])
      .rpc();

    const metadataAfterTrade = await itemNft.account.itemMetadata.fetch(
      tradedItem.itemMetadata,
    );
    expect(metadataAfterTrade.owner.toBase58()).to.eq(
      buyer.publicKey.toBase58(),
    );

    const sellerAfter = await readTokenAmount(
      sellerMagicAta,
      TOKEN_2022_PROGRAM_ID,
    );
    const buyerAfter = await readTokenAmount(
      buyerMagicAta,
      TOKEN_2022_PROGRAM_ID,
    );
    expect(sellerAfter).to.eq(sellerBefore + tradePrice);
    expect(buyerAfter).to.eq(buyerBefore - tradePrice);

    await expectReject(
      marketplace.methods
        .tradeItem()
        .accounts({
          seller,
          buyer: buyer.publicKey,
          gameConfig,
          itemMetadata: tradedItem.itemMetadata,
          nftMint: tradedItem.mint.publicKey,
          sellerNftAta: tradedItem.ownerNftAta,
          buyerNftAta,
          itemMintAuthority,
          magicMint,
          sellerMagicAta,
          buyerMagicAta,
          itemNftProgram: itemNft.programId,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
          nftTokenProgram: TOKEN_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          systemProgram: SYSTEM_PROGRAM,
        })
        .signers([buyer])
        .rpc(),
    );
  });
});
