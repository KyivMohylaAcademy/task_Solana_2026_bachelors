import * as anchor from "@coral-xyz/anchor";
import { expect } from "chai";
import {
  ASSOCIATED_TOKEN_PROGRAM_ID,
  createMint,
  getAccount,
  getAssociatedTokenAddressSync,
  getOrCreateAssociatedTokenAccount,
  TOKEN_2022_PROGRAM_ID,
} from "@solana/spl-token";
import { BN, Program } from "@coral-xyz/anchor";
import { Keypair, PublicKey, SystemProgram } from "@solana/web3.js";

const GAME_CONFIG_SEED = "game_config";
const MAGIC_CONFIG_SEED = "magic_token_config";
const PLAYER_SEED = "player";
const CALLER_AUTHORITY_SEED = "caller_authority";
const RESOURCE_MINT_AUTHORITY_SEED = "resource_mint_authority";
const MAGIC_MINT_AUTHORITY_SEED = "magic_token_mint_authority";
const ITEM_MINT_AUTHORITY_SEED = "item_mint_authority";
const ITEM_METADATA_SEED = "item_metadata";

const RECIPES: Record<number, number[]> = {
  0: [1, 3, 0, 1, 0, 0],
  1: [2, 0, 1, 0, 0, 1],
  2: [0, 2, 1, 4, 0, 0],
  3: [0, 4, 2, 0, 0, 2],
};

describe("kozatskyi-business", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const resourceManager = anchor.workspace.ResourceManager as Program;
  const itemNft = anchor.workspace.ItemNft as Program;
  const crafting = anchor.workspace.Crafting as Program;
  const search = anchor.workspace.Search as Program;
  const marketplace = anchor.workspace.Marketplace as Program;
  const magicToken = anchor.workspace.MagicToken as Program;

  const admin = provider.wallet as anchor.Wallet;

  const [gameConfigPda] = PublicKey.findProgramAddressSync(
    [Buffer.from(GAME_CONFIG_SEED)],
    resourceManager.programId,
  );
  const [resourceMintAuthority] = PublicKey.findProgramAddressSync(
    [Buffer.from(RESOURCE_MINT_AUTHORITY_SEED)],
    resourceManager.programId,
  );
  const [magicConfigPda] = PublicKey.findProgramAddressSync(
    [Buffer.from(MAGIC_CONFIG_SEED)],
    magicToken.programId,
  );
  const [magicMintAuthority] = PublicKey.findProgramAddressSync(
    [Buffer.from(MAGIC_MINT_AUTHORITY_SEED)],
    magicToken.programId,
  );
  const [searchCallerAuthority] = PublicKey.findProgramAddressSync(
    [Buffer.from(CALLER_AUTHORITY_SEED)],
    search.programId,
  );
  const [craftingCallerAuthority] = PublicKey.findProgramAddressSync(
    [Buffer.from(CALLER_AUTHORITY_SEED)],
    crafting.programId,
  );
  const [marketplaceCallerAuthority] = PublicKey.findProgramAddressSync(
    [Buffer.from(CALLER_AUTHORITY_SEED)],
    marketplace.programId,
  );
  const [itemMintAuthority] = PublicKey.findProgramAddressSync(
    [Buffer.from(ITEM_MINT_AUTHORITY_SEED)],
    itemNft.programId,
  );
  const [playerPda] = PublicKey.findProgramAddressSync(
    [Buffer.from(PLAYER_SEED), admin.publicKey.toBuffer()],
    search.programId,
  );

  const magicMint = Keypair.generate();
  const resourceMints = Array.from({ length: 6 }, () => Keypair.generate());
  let resourceAtas: PublicKey[] = [];
  let magicAta: PublicKey;

  async function getTokenAmount(address: PublicKey): Promise<number> {
    const account = await getAccount(
      provider.connection,
      address,
      undefined,
      TOKEN_2022_PROGRAM_ID,
    );
    return Number(account.amount);
  }

  async function warpForward(slots = 200) {
    const currentSlot = await provider.connection.getSlot();
    await (provider.connection as any)._rpcRequest("warpSlot", [currentSlot + slots]);
  }

  async function currentResourceBalances(): Promise<number[]> {
    return Promise.all(resourceAtas.map((address) => getTokenAmount(address)));
  }

  async function expectRpcFailure(promise: Promise<unknown>) {
    let failed = false;
    try {
      await promise;
    } catch (_error) {
      failed = true;
    }
    expect(failed).to.equal(true);
  }

  function findCraftableItem(balances: number[]): number | null {
    for (const [itemType, recipe] of Object.entries(RECIPES)) {
      const canCraft = recipe.every((needed, index) => balances[index] >= needed);
      if (canCraft) {
        return Number(itemType);
      }
    }
    return null;
  }

  before(async () => {
    await magicToken.methods
      .initializeMagicToken()
      .accounts({
        admin: admin.publicKey,
        magicTokenConfig: magicConfigPda,
        magicMintAuthority,
        magicTokenMint: magicMint.publicKey,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([magicMint])
      .rpc();

    const resourceMintKeys = await Promise.all(
      resourceMints.map(async (mint) => {
        await createMint(
          provider.connection,
          admin.payer,
          resourceMintAuthority,
          resourceMintAuthority,
          0,
          mint,
          undefined,
          TOKEN_2022_PROGRAM_ID,
        );
        return mint.publicKey;
      }),
    );

    await resourceManager.methods
      .initializeGame(
        resourceMintKeys,
        magicMint.publicKey,
        [new BN(10), new BN(15), new BN(25), new BN(40)],
      )
      .accounts({
        admin: admin.publicKey,
        gameConfig: gameConfigPda,
        resourceMintAuthority,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    resourceAtas = await Promise.all(
      resourceMints.map(async (mint) => {
        const ata = await getOrCreateAssociatedTokenAccount(
          provider.connection,
          admin.payer,
          mint.publicKey,
          admin.publicKey,
          false,
          undefined,
          undefined,
          TOKEN_2022_PROGRAM_ID,
          ASSOCIATED_TOKEN_PROGRAM_ID,
        );
        return ata.address;
      }),
    );

    magicAta = (
      await getOrCreateAssociatedTokenAccount(
        provider.connection,
        admin.payer,
        magicMint.publicKey,
        admin.publicKey,
        false,
        undefined,
        undefined,
        TOKEN_2022_PROGRAM_ID,
        ASSOCIATED_TOKEN_PROGRAM_ID,
      )
    ).address;
  });

  it("initializes global config and mints", async () => {
    const gameConfig = await resourceManager.account.gameConfig.fetch(gameConfigPda);
    const magicConfig = await magicToken.account.magicTokenConfig.fetch(magicConfigPda);

    expect(gameConfig.admin.toBase58()).to.equal(admin.publicKey.toBase58());
    expect(gameConfig.magicTokenMint.toBase58()).to.equal(magicMint.publicKey.toBase58());
    expect(gameConfig.resourceMints.map((mint: PublicKey) => mint.toBase58())).to.deep.equal(
      resourceMints.map((mint) => mint.publicKey.toBase58()),
    );
    expect(magicConfig.mint.toBase58()).to.equal(magicMint.publicKey.toBase58());
  });

  it("prevents unauthorized direct minting", async () => {
    const directAta = resourceAtas[0];

    await expectRpcFailure(
      resourceManager.methods
        .mintResource(0, new BN(1))
        .accounts({
          gameConfig: gameConfigPda,
          callerProgram: search.programId,
          callerAuthority: searchCallerAuthority,
          resourceMintAuthority,
          resourceMint: resourceMints[0].publicKey,
          destinationTokenAccount: directAta,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
        })
        .rpc(),
    );

    await expectRpcFailure(
      magicToken.methods
        .mintMagic(new BN(5))
        .accounts({
          magicTokenConfig: magicConfigPda,
          callerProgram: marketplace.programId,
          callerAuthority: marketplaceCallerAuthority,
          magicMintAuthority,
          magicTokenMint: magicMint.publicKey,
          destinationTokenAccount: magicAta,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
        })
        .rpc(),
    );
  });

  it("searches resources with cooldown enforcement", async () => {
    const remainingAccounts = resourceMints.flatMap((mint, index) => [
      { pubkey: mint.publicKey, isWritable: true, isSigner: false },
      { pubkey: resourceAtas[index], isWritable: true, isSigner: false },
    ]);

    await search.methods
      .searchResources()
      .accounts({
        owner: admin.publicKey,
        player: playerPda,
        gameConfig: gameConfigPda,
        searchProgram: search.programId,
        callerAuthority: searchCallerAuthority,
        resourceMintAuthority,
        resourceManagerProgram: resourceManager.programId,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .remainingAccounts(remainingAccounts)
      .rpc();

    const balances = await currentResourceBalances();
    expect(balances.reduce((sum, value) => sum + value, 0)).to.equal(3);

    await expectRpcFailure(
      search.methods
        .searchResources()
        .accounts({
          owner: admin.publicKey,
          player: playerPda,
          gameConfig: gameConfigPda,
          searchProgram: search.programId,
          callerAuthority: searchCallerAuthority,
          resourceMintAuthority,
          resourceManagerProgram: resourceManager.programId,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
          systemProgram: SystemProgram.programId,
        })
        .remainingAccounts(remainingAccounts)
        .rpc(),
    );
  });

  it("crafts an item after enough searches and sells it for MagicToken", async () => {
    let balances = await currentResourceBalances();
    let itemType = findCraftableItem(balances);
    const remainingAccounts = resourceMints.flatMap((mint, index) => [
      { pubkey: mint.publicKey, isWritable: true, isSigner: false },
      { pubkey: resourceAtas[index], isWritable: true, isSigner: false },
    ]);

    for (let attempt = 0; itemType === null && attempt < 12; attempt += 1) {
      await warpForward();
      await search.methods
        .searchResources()
        .accounts({
          owner: admin.publicKey,
          player: playerPda,
          gameConfig: gameConfigPda,
          searchProgram: search.programId,
          callerAuthority: searchCallerAuthority,
          resourceMintAuthority,
          resourceManagerProgram: resourceManager.programId,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
          systemProgram: SystemProgram.programId,
        })
        .remainingAccounts(remainingAccounts)
        .rpc();

      balances = await currentResourceBalances();
      itemType = findCraftableItem(balances);
    }

    expect(itemType).to.not.equal(null);
    const chosenItemType = itemType as number;
    const itemMint = await createMint(
      provider.connection,
      admin.payer,
      itemMintAuthority,
      itemMintAuthority,
      0,
      undefined,
      undefined,
      TOKEN_2022_PROGRAM_ID,
    );
    const [itemMetadataPda] = PublicKey.findProgramAddressSync(
      [Buffer.from(ITEM_METADATA_SEED), itemMint.toBuffer()],
      itemNft.programId,
    );
    const ownerItemToken = getAssociatedTokenAddressSync(
      itemMint,
      admin.publicKey,
      false,
      TOKEN_2022_PROGRAM_ID,
      ASSOCIATED_TOKEN_PROGRAM_ID,
    );
    await getOrCreateAssociatedTokenAccount(
      provider.connection,
      admin.payer,
      itemMint,
      admin.publicKey,
      false,
      undefined,
      undefined,
      TOKEN_2022_PROGRAM_ID,
      ASSOCIATED_TOKEN_PROGRAM_ID,
    );
    const recipe = RECIPES[chosenItemType];

    await crafting.methods
      .craftItem(chosenItemType)
      .accounts({
        owner: admin.publicKey,
        gameConfig: gameConfigPda,
        craftingProgram: crafting.programId,
        callerAuthority: craftingCallerAuthority,
        itemMintAuthority,
        woodMint: resourceMints[0].publicKey,
        ironMint: resourceMints[1].publicKey,
        goldMint: resourceMints[2].publicKey,
        leatherMint: resourceMints[3].publicKey,
        stoneMint: resourceMints[4].publicKey,
        diamondMint: resourceMints[5].publicKey,
        ownerWoodTokenAccount: resourceAtas[0],
        ownerIronTokenAccount: resourceAtas[1],
        ownerGoldTokenAccount: resourceAtas[2],
        ownerLeatherTokenAccount: resourceAtas[3],
        ownerStoneTokenAccount: resourceAtas[4],
        ownerDiamondTokenAccount: resourceAtas[5],
        itemMint,
        ownerItemTokenAccount: ownerItemToken,
        itemMetadata: itemMetadataPda,
        resourceManagerProgram: resourceManager.programId,
        itemNftProgram: itemNft.programId,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([])
      .rpc();

    const balancesAfterCraft = await currentResourceBalances();
    recipe.forEach((needed, index) => {
      expect(balancesAfterCraft[index]).to.equal(balances[index] - needed);
    });

    const metadata = await itemNft.account.itemMetadata.fetch(itemMetadataPda);
    expect(metadata.itemType).to.equal(chosenItemType);
    expect(metadata.owner.toBase58()).to.equal(admin.publicKey.toBase58());
    expect(metadata.mint.toBase58()).to.equal(itemMint.toBase58());
    expect(await getTokenAmount(ownerItemToken)).to.equal(1);

    const magicBefore = await getTokenAmount(magicAta);

    await marketplace.methods
      .sellItem()
      .accounts({
        seller: admin.publicKey,
        gameConfig: gameConfigPda,
        magicTokenConfig: magicConfigPda,
        marketplaceProgram: marketplace.programId,
        callerAuthority: marketplaceCallerAuthority,
        magicMintAuthority,
        itemMetadata: itemMetadataPda,
        itemMint,
        sellerItemTokenAccount: ownerItemToken,
        magicTokenMint: magicMint.publicKey,
        sellerMagicTokenAccount: magicAta,
        resourceManagerProgram: resourceManager.programId,
        itemNftProgram: itemNft.programId,
        magicTokenProgram: magicToken.programId,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
      })
      .rpc();

    const gameConfig = await resourceManager.account.gameConfig.fetch(gameConfigPda);
    const magicAfter = await getTokenAmount(magicAta);
    expect(magicAfter - magicBefore).to.equal(Number(gameConfig.itemPrices[chosenItemType]));
    expect(await getTokenAmount(ownerItemToken)).to.equal(0);

    const closedMetadata = await provider.connection.getAccountInfo(itemMetadataPda);
    expect(closedMetadata).to.equal(null);
  });
});
