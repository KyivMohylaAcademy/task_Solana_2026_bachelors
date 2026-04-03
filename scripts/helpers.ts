import * as anchor from "@coral-xyz/anchor";
import { BN, Idl, Program, web3 } from "@coral-xyz/anchor";
import {
  ASSOCIATED_TOKEN_PROGRAM_ID,
  getOrCreateAssociatedTokenAccount,
  TOKEN_2022_PROGRAM_ID,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";
import { readFileSync } from "fs";
import path from "path";

import {
  ITEM_PRICES,
  PROGRAM_IDS,
  TOKEN_METADATA_PROGRAM_ID,
  craftingAuthorityPda,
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
} from "../tests/helpers/game";

const { SystemProgram, SYSVAR_RENT_PUBKEY } = web3;

export type GamePrograms = {
  resourceManager: Program;
  itemNft: Program;
  crafting: Program;
  search: Program;
  marketplace: Program;
  magicToken: Program;
};

export type GameContext = {
  provider: anchor.AnchorProvider;
  programs: GamePrograms;
  user: web3.Keypair;
  resourceMints: web3.PublicKey[];
};

function loadIdl(name: string, address: web3.PublicKey): Idl {
  const idlPath = path.join(__dirname, "..", "target", "idl", `${name}.json`);
  const raw = JSON.parse(readFileSync(idlPath, "utf8")) as Idl & { address?: string };
  raw.address = address.toBase58();
  return raw;
}

function loadProgram(
  name: string,
  address: web3.PublicKey,
  provider: anchor.AnchorProvider,
): Program {
  return new Program(loadIdl(name, address), provider);
}

export function getContext(): GameContext {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  return {
    provider,
    programs: {
      resourceManager: loadProgram(
        "resource_manager",
        PROGRAM_IDS.resourceManager,
        provider,
      ),
      itemNft: loadProgram("item_nft", PROGRAM_IDS.itemNft, provider),
      crafting: loadProgram("crafting", PROGRAM_IDS.crafting, provider),
      search: loadProgram("search", PROGRAM_IDS.search, provider),
      marketplace: loadProgram("marketplace", PROGRAM_IDS.marketplace, provider),
      magicToken: loadProgram("magic_token", PROGRAM_IDS.magicToken, provider),
    },
    user: (provider.wallet as anchor.Wallet & { payer: web3.Keypair }).payer,
    resourceMints: Array.from({ length: 6 }, (_, index) => resourceMintPda(index)),
  };
}

export async function ensureResourceAccounts(context: GameContext): Promise<void> {
  await Promise.all(
    context.resourceMints.map((mint) =>
      getOrCreateAssociatedTokenAccount(
        context.provider.connection,
        context.user,
        mint,
        context.user.publicKey,
        false,
        undefined,
        undefined,
        TOKEN_2022_PROGRAM_ID,
      ),
    ),
  );
}

export async function ensureRewardAccount(context: GameContext): Promise<void> {
  await getOrCreateAssociatedTokenAccount(
    context.provider.connection,
    context.user,
    magicMintPda(),
    context.user.publicKey,
    false,
    undefined,
    undefined,
    TOKEN_2022_PROGRAM_ID,
  );
}

export function parseItemType(input: string | undefined): number {
  const normalized = (input ?? "saber").toLowerCase();
  switch (normalized) {
    case "saber":
      return 0;
    case "staff":
      return 1;
    case "armor":
      return 2;
    case "bracelet":
      return 3;
    default:
      throw new Error(`Unknown item type: ${input}`);
  }
}

export const pdas = {
  gameConfig: gameConfigPda,
  resourceAuthority: resourceAuthorityPda,
  searchAuthority: searchAuthorityPda,
  craftingAuthority: craftingAuthorityPda,
  itemAuthority: itemAuthorityPda,
  marketplaceAuthority: marketplaceAuthorityPda,
  magicAuthority: magicAuthorityPda,
  magicMint: magicMintPda,
  player: playerPda,
  itemMetadata: itemMetadataPda,
  listing: listingPda,
  metadata: metadataPda,
  masterEdition: masterEditionPda,
  marketplaceItemVaultAta,
  rewardAta,
  itemAta,
  resourceAta,
};

export const accounts = {
  systemProgram: SystemProgram.programId,
  rent: SYSVAR_RENT_PUBKEY,
  token2022Program: TOKEN_2022_PROGRAM_ID,
  tokenProgram: TOKEN_PROGRAM_ID,
  associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
  tokenMetadataProgram: TOKEN_METADATA_PROGRAM_ID,
};

export { BN, ITEM_PRICES, resourceRemainingAccounts };
