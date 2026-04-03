import { web3 } from "@coral-xyz/anchor";
import {
  getAssociatedTokenAddressSync,
  TOKEN_2022_PROGRAM_ID,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";

export const PROGRAM_IDS = {
  resourceManager: new web3.PublicKey("FwRhimCPgRKjDSJ9io1r9r4AMGeXUdfzZqoqdYyjZpSt"),
  itemNft: new web3.PublicKey("5MHy1p3EFXXQXvJjBeqJfSVwKzi2qnGCVKkV3vBYt1d7"),
  crafting: new web3.PublicKey("2sBgFj6GYAX5UAgnnYakKLnMMmtAjD7nF525kenqHxaP"),
  search: new web3.PublicKey("2TLQQzxvsbNCSFL847pXGog5VYvQ9kvZVkSW25cKcQsA"),
  marketplace: new web3.PublicKey("C36bEqBzp8XSQpLxPdbX2fphsnNMibKJZpAvhtB5GGmB"),
  magicToken: new web3.PublicKey("4Y2EU2aWGKNfRZH5TzabeZcc8dmNELcxQt6SMEgYqLGk"),
};

const SEEDS = {
  gameConfig: "game-config",
  resourceAuthority: "resource-authority",
  resourceMint: "resource-mint",
  player: "player",
  searchAuthority: "search-authority",
  craftingAuthority: "crafting-authority",
  itemAuthority: "item-authority",
  itemMetadata: "item-metadata",
  marketplaceAuthority: "marketplace-authority",
  listing: "listing",
  magicAuthority: "magic-authority",
  magicMint: "magic-token-mint",
  metadata: "metadata",
  edition: "edition",
};

export const TOKEN_METADATA_PROGRAM_ID = new web3.PublicKey(
  "metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s",
);

export const ITEM_PRICES = [100, 200, 300, 400];
export const RESOURCE_SYMBOLS = [
  "WOOD",
  "IRON",
  "GOLD",
  "LEATHER",
  "STONE",
  "DIAMOND",
];

export function gameConfigPda(): web3.PublicKey {
  return web3.PublicKey.findProgramAddressSync(
    [Buffer.from(SEEDS.gameConfig)],
    PROGRAM_IDS.resourceManager,
  )[0];
}

export function resourceAuthorityPda(): web3.PublicKey {
  return web3.PublicKey.findProgramAddressSync(
    [Buffer.from(SEEDS.resourceAuthority)],
    PROGRAM_IDS.resourceManager,
  )[0];
}

export function resourceMintPda(index: number): web3.PublicKey {
  return web3.PublicKey.findProgramAddressSync(
    [Buffer.from(SEEDS.resourceMint), Buffer.from([index])],
    PROGRAM_IDS.resourceManager,
  )[0];
}

export function playerPda(owner: web3.PublicKey): web3.PublicKey {
  return web3.PublicKey.findProgramAddressSync(
    [Buffer.from(SEEDS.player), owner.toBuffer()],
    PROGRAM_IDS.search,
  )[0];
}

export function searchAuthorityPda(): web3.PublicKey {
  return web3.PublicKey.findProgramAddressSync(
    [Buffer.from(SEEDS.searchAuthority)],
    PROGRAM_IDS.search,
  )[0];
}

export function craftingAuthorityPda(): web3.PublicKey {
  return web3.PublicKey.findProgramAddressSync(
    [Buffer.from(SEEDS.craftingAuthority)],
    PROGRAM_IDS.crafting,
  )[0];
}

export function itemAuthorityPda(): web3.PublicKey {
  return web3.PublicKey.findProgramAddressSync(
    [Buffer.from(SEEDS.itemAuthority)],
    PROGRAM_IDS.itemNft,
  )[0];
}

export function itemMetadataPda(itemMint: web3.PublicKey): web3.PublicKey {
  return web3.PublicKey.findProgramAddressSync(
    [Buffer.from(SEEDS.itemMetadata), itemMint.toBuffer()],
    PROGRAM_IDS.itemNft,
  )[0];
}

export function metadataPda(itemMint: web3.PublicKey): web3.PublicKey {
  return web3.PublicKey.findProgramAddressSync(
    [
      Buffer.from(SEEDS.metadata),
      TOKEN_METADATA_PROGRAM_ID.toBuffer(),
      itemMint.toBuffer(),
    ],
    TOKEN_METADATA_PROGRAM_ID,
  )[0];
}

export function masterEditionPda(itemMint: web3.PublicKey): web3.PublicKey {
  return web3.PublicKey.findProgramAddressSync(
    [
      Buffer.from(SEEDS.metadata),
      TOKEN_METADATA_PROGRAM_ID.toBuffer(),
      itemMint.toBuffer(),
      Buffer.from(SEEDS.edition),
    ],
    TOKEN_METADATA_PROGRAM_ID,
  )[0];
}

export function marketplaceAuthorityPda(): web3.PublicKey {
  return web3.PublicKey.findProgramAddressSync(
    [Buffer.from(SEEDS.marketplaceAuthority)],
    PROGRAM_IDS.marketplace,
  )[0];
}

export function listingPda(itemMint: web3.PublicKey): web3.PublicKey {
  return web3.PublicKey.findProgramAddressSync(
    [Buffer.from(SEEDS.listing), itemMint.toBuffer()],
    PROGRAM_IDS.marketplace,
  )[0];
}

export function magicAuthorityPda(): web3.PublicKey {
  return web3.PublicKey.findProgramAddressSync(
    [Buffer.from(SEEDS.magicAuthority)],
    PROGRAM_IDS.magicToken,
  )[0];
}

export function magicMintPda(): web3.PublicKey {
  return web3.PublicKey.findProgramAddressSync(
    [Buffer.from(SEEDS.magicMint)],
    PROGRAM_IDS.magicToken,
  )[0];
}

export function resourceAta(
  owner: web3.PublicKey,
  mint: web3.PublicKey,
): web3.PublicKey {
  return getAssociatedTokenAddressSync(
    mint,
    owner,
    false,
    TOKEN_2022_PROGRAM_ID,
  );
}

export function rewardAta(
  owner: web3.PublicKey,
  mint: web3.PublicKey,
): web3.PublicKey {
  return getAssociatedTokenAddressSync(
    mint,
    owner,
    false,
    TOKEN_2022_PROGRAM_ID,
  );
}

export function itemAta(
  owner: web3.PublicKey,
  mint: web3.PublicKey,
  allowOwnerOffCurve = false,
): web3.PublicKey {
  return getAssociatedTokenAddressSync(
    mint,
    owner,
    allowOwnerOffCurve,
    TOKEN_PROGRAM_ID,
  );
}

export function marketplaceItemVaultAta(mint: web3.PublicKey): web3.PublicKey {
  return itemAta(marketplaceAuthorityPda(), mint, true);
}

export function resourceRemainingAccounts(
  owner: web3.PublicKey,
  resourceMints: web3.PublicKey[],
): { pubkey: web3.PublicKey; isSigner: boolean; isWritable: boolean }[] {
  return resourceMints.flatMap((mint) => [
    { pubkey: mint, isSigner: false, isWritable: true },
    { pubkey: resourceAta(owner, mint), isSigner: false, isWritable: true },
  ]);
}

export async function expectFailure(
  promise: Promise<unknown>,
  expected?: string,
): Promise<void> {
  try {
    await promise;
  } catch (error) {
    if (expected) {
      const message = JSON.stringify(error);
      if (!message.includes(expected)) {
        throw error;
      }
    }
    return;
  }
  throw new Error("Expected transaction to fail");
}
