import * as anchor from "@coral-xyz/anchor";
import { assert } from "chai";
import {
  ASSOCIATED_TOKEN_PROGRAM_ID,
  TOKEN_2022_PROGRAM_ID,
  TOKEN_PROGRAM_ID,
  createAssociatedTokenAccountIdempotentInstruction,
  getAccount,
  getAssociatedTokenAddressSync,
  getMint,
} from "@solana/spl-token";
import {
  ComputeBudgetProgram,
  Keypair,
  PublicKey,
  Signer,
  SystemProgram,
  SYSVAR_RENT_PUBKEY,
  Transaction,
} from "@solana/web3.js";

export const RESOURCE_NAMES = ["Wood", "Iron", "Gold", "Leather", "Stone", "Diamond"];
export const ITEM_NAMES = ["Cossack Saber", "Elder Staff", "Characternik Armor", "Battle Bracelet"];
export const ITEM_PRICES = [10, 15, 20, 25];
export const RECIPES = [
  [1, 3, 0, 1, 0, 0],
  [2, 0, 1, 0, 0, 1],
  [0, 2, 1, 4, 0, 0],
  [0, 4, 2, 0, 0, 2],
];
export const SEARCH_COOLDOWN_MS = 2200;
export const SYSVAR_INSTRUCTIONS_PUBKEY = new PublicKey(
  "Sysvar1nstructions1111111111111111111111111"
);
export const MPL_TOKEN_METADATA_PROGRAM_ID = new PublicKey(
  "metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s"
);
export const HIGH_COMPUTE_LIMIT = 400_000;

const ZERO_PUBKEY = new PublicKey(new Uint8Array(32));
const ERROR_ALIASES: Record<string, string[]> = {
  "Invalid resource ID": ["Невалідний ідентифікатор ресурсу"],
  "Unauthorized caller": ["Неавторизований виклик"],
  Unauthorized: ["Неавторизований виклик"],
  "Invalid remaining accounts": ["Невалідний набір remaining accounts"],
  cooldown: ["Кулдаун"],
  "Invalid item type": ["Невалідний тип предмета"],
  "Insufficient resources": ["Недостатньо ресурсів"],
  "Not the seller": ["Операцію може виконати лише продавець"],
};

export type TestPrograms = {
  resourceManager: any;
  magicToken: any;
  search: any;
  itemNft: any;
  crafting: any;
  marketplace: any;
};

export type GameAddresses = {
  gameConfig: PublicKey;
  mintAuthority: PublicKey;
  magicMint: PublicKey;
  magicAuthority: PublicKey;
  searchAuthority: PublicKey;
  craftingAuthority: PublicKey;
  nftAuthority: PublicKey;
  marketplaceAuthority: PublicKey;
  resourceMints: PublicKey[];
};

export type CraftedItem = {
  itemType: number;
  mint: Keypair;
  tokenAccount: PublicKey;
  itemMetadata: PublicKey;
  metadataAccount: PublicKey;
  masterEdition: PublicKey;
};

export function getProvider(): anchor.AnchorProvider {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  return provider;
}

export function getPrograms(): TestPrograms {
  return {
    resourceManager: anchor.workspace.ResourceManager as any,
    magicToken: anchor.workspace.MagicToken as any,
    search: anchor.workspace.Search as any,
    itemNft: anchor.workspace.ItemNft as any,
    crafting: anchor.workspace.Crafting as any,
    marketplace: anchor.workspace.Marketplace as any,
  };
}

export function adminKeypair(provider: anchor.AnchorProvider): Keypair {
  return (provider.wallet as unknown as { payer: Keypair }).payer;
}

export function bn(value: number): anchor.BN {
  return new anchor.BN(value);
}

export function sleep(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

export async function expectError(
  promise: Promise<unknown>,
  expectedSubstring: string | string[]
): Promise<void> {
  try {
    await promise;
    assert.fail(`Expected error containing "${expectedSubstring}"`);
  } catch (error) {
    const message =
      (error as { error?: { errorMessage?: string }; message?: string }).error?.errorMessage ??
      (error as Error).message ??
      String(error);
    const expectedValues = Array.isArray(expectedSubstring)
      ? expectedSubstring
      : [expectedSubstring];
    const expandedExpectedValues = Array.from(
      new Set(
        expectedValues.flatMap((expected) => [expected, ...(ERROR_ALIASES[expected] ?? [])])
      )
    );
    assert(
      expandedExpectedValues.some((expected) => message.includes(expected)),
      `expected '${message}' to include one of: ${expandedExpectedValues.join(", ")}`
    );
  }
}

export async function airdrop(
  provider: anchor.AnchorProvider,
  recipient: PublicKey,
  amountLamports: number = 2 * anchor.web3.LAMPORTS_PER_SOL
): Promise<void> {
  const payer = adminKeypair(provider);
  const tx = new Transaction().add(
    SystemProgram.transfer({
      fromPubkey: payer.publicKey,
      toPubkey: recipient,
      lamports: amountLamports,
    })
  );
  await provider.sendAndConfirm(tx, withoutProviderSigner(provider, [payer]));
}

export function getAta(
  mint: PublicKey,
  owner: PublicKey,
  tokenProgram: PublicKey = TOKEN_PROGRAM_ID,
  allowOwnerOffCurve = false
): PublicKey {
  return getAssociatedTokenAddressSync(
    mint,
    owner,
    allowOwnerOffCurve,
    tokenProgram,
    ASSOCIATED_TOKEN_PROGRAM_ID
  );
}

export async function ensureAta(
  provider: anchor.AnchorProvider,
  payer: Keypair,
  mint: PublicKey,
  owner: PublicKey,
  tokenProgram: PublicKey = TOKEN_PROGRAM_ID,
  allowOwnerOffCurve = false,
  extraSigners: Signer[] = []
): Promise<PublicKey> {
  const ata = getAta(mint, owner, tokenProgram, allowOwnerOffCurve);
  const tx = new Transaction().add(
    createAssociatedTokenAccountIdempotentInstruction(
      payer.publicKey,
      ata,
      owner,
      mint,
      tokenProgram,
      ASSOCIATED_TOKEN_PROGRAM_ID
    )
  );
  await provider.sendAndConfirm(tx, withoutProviderSigner(provider, [payer, ...extraSigners]));
  return ata;
}

export async function getTokenBalance(
  connection: anchor.web3.Connection,
  tokenAccount: PublicKey,
  tokenProgram: PublicKey = TOKEN_PROGRAM_ID
): Promise<number> {
  for (let attempt = 0; attempt < 5; attempt += 1) {
    try {
      const account = await getAccount(connection, tokenAccount, "confirmed", tokenProgram);
      return Number(account.amount);
    } catch {
      if (attempt === 4) {
        return 0;
      }
      await sleep(100);
    }
  }
}

export function highComputeInstruction() {
  return ComputeBudgetProgram.setComputeUnitLimit({ units: HIGH_COMPUTE_LIMIT });
}

export async function getMintDecimals(
  connection: anchor.web3.Connection,
  mint: PublicKey,
  tokenProgram: PublicKey
): Promise<number> {
  const mintInfo = await getMint(connection, mint, "confirmed", tokenProgram);
  return mintInfo.decimals;
}

export async function fetchNullable<T>(
  fetcher: () => Promise<T>
): Promise<T | null> {
  try {
    return await fetcher();
  } catch {
    return null;
  }
}

export function withoutProviderSigner(
  provider: anchor.AnchorProvider,
  signers: Signer[]
): Signer[] {
  return signers.filter((signer) => !signer.publicKey.equals(provider.wallet.publicKey));
}

function isConfirmationTimeout(error: unknown): boolean {
  const message = (error as Error).message ?? String(error);
  return message.includes("Transaction was not confirmed in 30.00 seconds");
}

async function waitForAccountPresence(
  connection: anchor.web3.Connection,
  address: PublicKey,
  shouldExist: boolean,
  attempts = 60,
  delayMs = 500
): Promise<boolean> {
  for (let attempt = 0; attempt < attempts; attempt += 1) {
    const account = await connection.getAccountInfo(address, "confirmed");
    if ((account !== null) === shouldExist) {
      return true;
    }
    await sleep(delayMs);
  }

  return false;
}

export function findGameConfigPDA(programId: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync([Buffer.from("game_config")], programId);
}

export function findMintAuthorityPDA(programId: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync([Buffer.from("mint_authority")], programId);
}

export function findResourceMintPDA(resourceId: number, programId: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("resource_mint"), Buffer.from([resourceId])],
    programId
  );
}

export function findMagicMintPDA(programId: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync([Buffer.from("magic_mint")], programId);
}

export function findMagicAuthorityPDA(programId: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync([Buffer.from("magic_authority")], programId);
}

export function findPlayerPDA(owner: PublicKey, programId: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync([Buffer.from("player"), owner.toBuffer()], programId);
}

export function findSearchAuthorityPDA(programId: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync([Buffer.from("search_authority")], programId);
}

export function findCraftingAuthorityPDA(programId: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync([Buffer.from("crafting_authority")], programId);
}

export function findNftAuthorityPDA(programId: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync([Buffer.from("nft_authority")], programId);
}

export function findItemMetadataPDA(nftMint: PublicKey, programId: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync([Buffer.from("item"), nftMint.toBuffer()], programId);
}

export function findListingPDA(nftMint: PublicKey, programId: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync([Buffer.from("listing"), nftMint.toBuffer()], programId);
}

export function findMarketplaceAuthorityPDA(programId: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync([Buffer.from("marketplace_authority")], programId);
}

export function findMetadataAddress(mint: PublicKey): PublicKey {
  const [address] = PublicKey.findProgramAddressSync(
    [Buffer.from("metadata"), MPL_TOKEN_METADATA_PROGRAM_ID.toBuffer(), mint.toBuffer()],
    MPL_TOKEN_METADATA_PROGRAM_ID
  );
  return address;
}

export function findMasterEditionAddress(mint: PublicKey): PublicKey {
  const [address] = PublicKey.findProgramAddressSync(
    [
      Buffer.from("metadata"),
      MPL_TOKEN_METADATA_PROGRAM_ID.toBuffer(),
      mint.toBuffer(),
      Buffer.from("edition"),
    ],
    MPL_TOKEN_METADATA_PROGRAM_ID
  );
  return address;
}

export function deriveGameAddresses(programs: TestPrograms): GameAddresses {
  const [gameConfig] = findGameConfigPDA(programs.resourceManager.programId);
  const [mintAuthority] = findMintAuthorityPDA(programs.resourceManager.programId);
  const [magicMint] = findMagicMintPDA(programs.magicToken.programId);
  const [magicAuthority] = findMagicAuthorityPDA(programs.magicToken.programId);
  const [searchAuthority] = findSearchAuthorityPDA(programs.search.programId);
  const [craftingAuthority] = findCraftingAuthorityPDA(programs.crafting.programId);
  const [nftAuthority] = findNftAuthorityPDA(programs.itemNft.programId);
  const [marketplaceAuthority] = findMarketplaceAuthorityPDA(programs.marketplace.programId);
  const resourceMints = Array.from({ length: RESOURCE_NAMES.length }, (_, index) => {
    const [mint] = findResourceMintPDA(index, programs.resourceManager.programId);
    return mint;
  });

  return {
    gameConfig,
    mintAuthority,
    magicMint,
    magicAuthority,
    searchAuthority,
    craftingAuthority,
    nftAuthority,
    marketplaceAuthority,
    resourceMints,
  };
}

export async function ensureGameInitialized(
  provider: anchor.AnchorProvider,
  programs: TestPrograms
): Promise<GameAddresses> {
  const admin = adminKeypair(provider);
  const addresses = deriveGameAddresses(programs);

  const existingConfig = await fetchNullable(() =>
    programs.resourceManager.account.gameConfig.fetch(addresses.gameConfig)
  );

  if (!existingConfig) {
    await programs.resourceManager.methods
      .initializeGame(ITEM_PRICES.map((price) => bn(price)) as [
        anchor.BN,
        anchor.BN,
        anchor.BN,
        anchor.BN
      ])
      .accounts({
        admin: admin.publicKey,
        gameConfig: addresses.gameConfig,
        systemProgram: SystemProgram.programId,
      })
      .rpc();
  }

  let config = await programs.resourceManager.account.gameConfig.fetch(addresses.gameConfig);

  for (let resourceId = 0; resourceId < RESOURCE_NAMES.length; resourceId += 1) {
    const mintExists = await provider.connection.getAccountInfo(addresses.resourceMints[resourceId]);
    if (
      mintExists &&
      config.resourceMints[resourceId].equals(addresses.resourceMints[resourceId])
    ) {
      continue;
    }

    await programs.resourceManager.methods
      .createResourceMint(resourceId)
      .accounts({
        admin: admin.publicKey,
        gameConfig: addresses.gameConfig,
        resourceMint: addresses.resourceMints[resourceId],
        mintAuthority: addresses.mintAuthority,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .rpc();
  }

  config = await programs.resourceManager.account.gameConfig.fetch(addresses.gameConfig);

  const magicMintExists = await provider.connection.getAccountInfo(addresses.magicMint);
  if (!magicMintExists && config.magicTokenMint.equals(ZERO_PUBKEY)) {
    await programs.magicToken.methods
      .initializeMagicToken()
      .accounts({
        admin: admin.publicKey,
        gameConfig: addresses.gameConfig,
        magicMint: addresses.magicMint,
        magicAuthority: addresses.magicAuthority,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
        resourceManagerProgram: programs.resourceManager.programId,
        systemProgram: SystemProgram.programId,
      })
      .rpc();
  } else if (!config.magicTokenMint.equals(addresses.magicMint) && magicMintExists) {
    await programs.resourceManager.methods
      .setMagicTokenMint()
      .accounts({
        admin: admin.publicKey,
        gameConfig: addresses.gameConfig,
        magicMint: addresses.magicMint,
      })
      .rpc();
  }

  return addresses;
}

export async function ensurePlayerRegistered(
  provider: anchor.AnchorProvider,
  programs: TestPrograms,
  owner: Keypair
): Promise<PublicKey> {
  const [player] = findPlayerPDA(owner.publicKey, programs.search.programId);
  const existing = await fetchNullable(() => programs.search.account.player.fetch(player));
  if (existing) {
    return player;
  }

  await programs.search.methods
    .registerPlayer()
    .accounts({
      owner: owner.publicKey,
      player,
      systemProgram: SystemProgram.programId,
    })
    .signers(withoutProviderSigner(provider, [owner]))
    .rpc();

  return player;
}

export async function ensureResourceAtas(
  provider: anchor.AnchorProvider,
  owner: Keypair,
  addresses: GameAddresses
): Promise<PublicKey[]> {
  const atas: PublicKey[] = [];
  for (const mint of addresses.resourceMints) {
    const ata = await ensureAta(provider, adminKeypair(provider), mint, owner.publicKey, TOKEN_2022_PROGRAM_ID);
    atas.push(ata);
  }
  return atas;
}

export async function ensureMagicAta(
  provider: anchor.AnchorProvider,
  owner: PublicKey
): Promise<PublicKey> {
  const programs = getPrograms();
  const addresses = deriveGameAddresses(programs);
  return ensureAta(
    provider,
    adminKeypair(provider),
    addresses.magicMint,
    owner,
    TOKEN_2022_PROGRAM_ID
  );
}

export async function getResourceBalances(
  provider: anchor.AnchorProvider,
  owner: PublicKey,
  addresses: GameAddresses
): Promise<number[]> {
  const balances: number[] = [];
  for (const mint of addresses.resourceMints) {
    const ata = getAta(mint, owner, TOKEN_2022_PROGRAM_ID);
    balances.push(await getTokenBalance(provider.connection, ata, TOKEN_2022_PROGRAM_ID));
  }
  return balances;
}

export function hasRecipeBalances(balances: number[], recipe: number[]): boolean {
  return recipe.every((required, index) => balances[index] >= required);
}

export async function searchOnce(
  provider: anchor.AnchorProvider,
  programs: TestPrograms,
  owner: Keypair,
  addresses: GameAddresses,
  player: PublicKey
): Promise<string> {
  const resourceAtas = await ensureResourceAtas(provider, owner, addresses);
  const remainingAccounts = [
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
  ];

  const signature = await programs.search.methods
    .searchResources()
    .accounts({
      owner: owner.publicKey,
      player,
      gameConfig: addresses.gameConfig,
      mintAuthority: addresses.mintAuthority,
      searchAuthority: addresses.searchAuthority,
      resourceManagerProgram: programs.resourceManager.programId,
      tokenProgram: TOKEN_2022_PROGRAM_ID,
    })
    .remainingAccounts(remainingAccounts)
    .signers(withoutProviderSigner(provider, [owner]))
    .rpc();

  await sleep(500);
  return signature;
}

export async function gatherResourcesForRecipe(
  provider: anchor.AnchorProvider,
  programs: TestPrograms,
  owner: Keypair,
  recipe: number[],
  maxAttempts = 20
): Promise<void> {
  const addresses = await ensureGameInitialized(provider, programs);
  const player = await ensurePlayerRegistered(provider, programs, owner);
  await ensureResourceAtas(provider, owner, addresses);

  for (let attempt = 0; attempt < maxAttempts; attempt += 1) {
    const balances = await getResourceBalances(provider, owner.publicKey, addresses);
    if (hasRecipeBalances(balances, recipe)) {
      return;
    }

    if (attempt > 0) {
      await sleep(SEARCH_COOLDOWN_MS);
    }

    try {
      await searchOnce(provider, programs, owner, addresses, player);
    } catch (error) {
      const message = (error as Error).message ?? String(error);
      if (!message.includes("cooldown")) {
        throw error;
      }
      await sleep(SEARCH_COOLDOWN_MS);
      await searchOnce(provider, programs, owner, addresses, player);
    }
  }

  const balances = await getResourceBalances(provider, owner.publicKey, addresses);
  assert.fail(
    `Failed to gather recipe ${JSON.stringify(recipe)}. Current balances: ${JSON.stringify(balances)}`
  );
}

export async function craftItem(
  provider: anchor.AnchorProvider,
  programs: TestPrograms,
  owner: Keypair,
  itemType: number
): Promise<CraftedItem> {
  const addresses = deriveGameAddresses(programs);
  const resourceAtas = await ensureResourceAtas(provider, owner, addresses);
  const mint = Keypair.generate();
  const tokenAccount = getAta(mint.publicKey, owner.publicKey);
  const [itemMetadata] = findItemMetadataPDA(mint.publicKey, programs.itemNft.programId);
  const metadataAccount = findMetadataAddress(mint.publicKey);
  const masterEdition = findMasterEditionAddress(mint.publicKey);

  const remainingAccounts = [
    ...addresses.resourceMints.map((resourceMint) => ({
      pubkey: resourceMint,
      isSigner: false,
      isWritable: true,
    })),
    ...resourceAtas.map((ata) => ({
      pubkey: ata,
      isSigner: false,
      isWritable: true,
    })),
    { pubkey: mint.publicKey, isSigner: true, isWritable: true },
    { pubkey: tokenAccount, isSigner: false, isWritable: true },
    { pubkey: itemMetadata, isSigner: false, isWritable: true },
    { pubkey: metadataAccount, isSigner: false, isWritable: true },
    { pubkey: masterEdition, isSigner: false, isWritable: true },
  ];

  await programs.crafting.methods
    .craftItem(itemType)
    .preInstructions([highComputeInstruction()])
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
    .remainingAccounts(remainingAccounts)
    .signers(withoutProviderSigner(provider, [owner, mint]))
    .rpc();

  await sleep(500);

  return {
    itemType,
    mint,
    tokenAccount,
    itemMetadata,
    metadataAccount,
    masterEdition,
  };
}

export async function listItem(
  provider: anchor.AnchorProvider,
  programs: TestPrograms,
  seller: Keypair,
  craftedItem: CraftedItem
): Promise<{ listing: PublicKey; escrowNftAccount: PublicKey }> {
  const addresses = deriveGameAddresses(programs);
  const [listing] = findListingPDA(craftedItem.mint.publicKey, programs.marketplace.programId);
  const escrowNftAccount = getAta(
    craftedItem.mint.publicKey,
    addresses.marketplaceAuthority,
    TOKEN_PROGRAM_ID,
    true
  );

  try {
    await programs.marketplace.methods
      .listItem()
      .preInstructions([highComputeInstruction()])
      .accounts({
        seller: seller.publicKey,
        gameConfig: addresses.gameConfig,
        nftMint: craftedItem.mint.publicKey,
        itemMetadata: craftedItem.itemMetadata,
        sellerNftAccount: craftedItem.tokenAccount,
        marketplaceAuthority: addresses.marketplaceAuthority,
        escrowNftAccount,
        listing,
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers(withoutProviderSigner(provider, [seller]))
      .rpc();
  } catch (error) {
    if (
      !isConfirmationTimeout(error) ||
      !(await waitForAccountPresence(provider.connection, listing, true))
    ) {
      throw error;
    }
  }

  await sleep(500);

  return { listing, escrowNftAccount };
}

export async function delistItem(
  provider: anchor.AnchorProvider,
  programs: TestPrograms,
  seller: Keypair,
  craftedItem: CraftedItem,
  listing: PublicKey,
  escrowNftAccount: PublicKey
): Promise<void> {
  const addresses = deriveGameAddresses(programs);

  try {
    await programs.marketplace.methods
      .delistItem()
      .preInstructions([highComputeInstruction()])
      .accounts({
        seller: seller.publicKey,
        nftMint: craftedItem.mint.publicKey,
        listing,
        marketplaceAuthority: addresses.marketplaceAuthority,
        escrowNftAccount,
        sellerNftAccount: craftedItem.tokenAccount,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .signers(withoutProviderSigner(provider, [seller]))
      .rpc();
  } catch (error) {
    if (
      !isConfirmationTimeout(error) ||
      !(await waitForAccountPresence(provider.connection, listing, false))
    ) {
      throw error;
    }
  }

  await sleep(500);
}

export async function buyItem(
  provider: anchor.AnchorProvider,
  programs: TestPrograms,
  buyer: Keypair,
  seller: PublicKey,
  craftedItem: CraftedItem,
  listing: PublicKey,
  escrowNftAccount: PublicKey
): Promise<PublicKey> {
  const addresses = deriveGameAddresses(programs);
  const sellerMagicAccount = await ensureAta(
    provider,
    adminKeypair(provider),
    addresses.magicMint,
    seller,
    TOKEN_2022_PROGRAM_ID
  );

  try {
    await programs.marketplace.methods
      .buyItem()
      .preInstructions([highComputeInstruction()])
      .accounts({
        buyer: buyer.publicKey,
        seller,
        gameConfig: addresses.gameConfig,
        nftMint: craftedItem.mint.publicKey,
        listing,
        marketplaceAuthority: addresses.marketplaceAuthority,
        escrowNftAccount,
        sellerMagicAccount,
        magicMint: addresses.magicMint,
        magicAuthority: addresses.magicAuthority,
        itemMetadata: craftedItem.itemMetadata,
        metadataAccount: craftedItem.metadataAccount,
        masterEdition: craftedItem.masterEdition,
        itemNftProgram: programs.itemNft.programId,
        magicTokenProgram: programs.magicToken.programId,
        mplTokenMetadataProgram: MPL_TOKEN_METADATA_PROGRAM_ID,
        sysvarInstructions: SYSVAR_INSTRUCTIONS_PUBKEY,
        tokenProgram: TOKEN_PROGRAM_ID,
        token2022Program: TOKEN_2022_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers(withoutProviderSigner(provider, [buyer]))
      .rpc();
  } catch (error) {
    if (
      !isConfirmationTimeout(error) ||
      !(await waitForAccountPresence(provider.connection, listing, false))
    ) {
      throw error;
    }
  }

  await sleep(500);

  return sellerMagicAccount;
}
