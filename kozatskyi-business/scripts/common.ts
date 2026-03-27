import * as anchor from "@coral-xyz/anchor";
import { BN, Program } from "@coral-xyz/anchor";
import {
  ASSOCIATED_TOKEN_PROGRAM_ID,
  createAssociatedTokenAccountIdempotent,
  getAccount,
  getAssociatedTokenAddressSync,
  TOKEN_2022_PROGRAM_ID,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";
import { Keypair, PublicKey } from "@solana/web3.js";
import fs from "fs";
import os from "os";
import path from "path";

import craftingIdl from "../target/idl/crafting.json";
import itemNftIdl from "../target/idl/item_nft.json";
import magicTokenIdl from "../target/idl/magic_token.json";
import marketplaceIdl from "../target/idl/marketplace.json";
import resourceManagerIdl from "../target/idl/resource_manager.json";
import searchIdl from "../target/idl/search.json";
import type { Crafting } from "../target/types/crafting";
import type { ItemNft } from "../target/types/item_nft";
import type { MagicToken } from "../target/types/magic_token";
import type { Marketplace } from "../target/types/marketplace";
import type { ResourceManager } from "../target/types/resource_manager";
import type { Search } from "../target/types/search";

export const ITEM_NAMES = [
  "Шабля козака",
  "Посох старійшини",
  "Броня характерника",
  "Бойовий браслет",
];
export const RESOURCE_NAMES = [
  "wood",
  "iron",
  "gold",
  "leather",
  "stone",
  "diamond",
];
export const DEFAULT_ITEM_PRICES = [10, 20, 30, 40];
export const TOKEN_METADATA_PROGRAM_ID = new PublicKey(
  "metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s"
);

type CliArgs = Record<string, string | boolean>;

export type LoadedPrograms = {
  crafting: Program<Crafting>;
  itemNft: Program<ItemNft>;
  magicToken: Program<MagicToken>;
  marketplace: Program<Marketplace>;
  resourceManager: Program<ResourceManager>;
  search: Program<Search>;
};

export function parseArgs(argv = process.argv.slice(2)): CliArgs {
  const args: CliArgs = {};

  for (let index = 0; index < argv.length; index += 1) {
    const part = argv[index];
    if (!part.startsWith("--")) {
      continue;
    }

    const trimmed = part.slice(2);
    const eqIndex = trimmed.indexOf("=");
    if (eqIndex >= 0) {
      args[trimmed.slice(0, eqIndex)] = trimmed.slice(eqIndex + 1);
      continue;
    }

    const next = argv[index + 1];
    if (next && !next.startsWith("--")) {
      args[trimmed] = next;
      index += 1;
      continue;
    }

    args[trimmed] = true;
  }

  return args;
}

export function hasFlag(args: CliArgs, name: string) {
  return args[name] === true;
}

export function readStringArg(
  args: CliArgs,
  name: string,
  defaultValue?: string
) {
  const value = args[name];
  if (typeof value === "string") {
    return value;
  }

  return defaultValue;
}

export function requireStringArg(args: CliArgs, name: string) {
  const value = readStringArg(args, name);
  if (!value) {
    throw new Error(`Missing required argument --${name}`);
  }

  return value;
}

export function usageAndExit(lines: string[]) {
  console.log(lines.join("\n"));
  process.exit(0);
}

export function parseItemType(rawValue: string) {
  const normalized = rawValue.trim().toLowerCase();
  const aliases = new Map<string, number>([
    ["0", 0],
    ["1", 1],
    ["2", 2],
    ["3", 3],
    ["sabre", 0],
    ["staff", 1],
    ["armor", 2],
    ["bracelet", 3],
    ["shablia", 0],
    ["posokh", 1],
    ["bronia", 2],
    ["braslet", 3],
  ]);
  const value = aliases.get(normalized);
  if (value === undefined) {
    throw new Error(`Unsupported item value: ${rawValue}`);
  }

  return value;
}

export function parsePriceList(rawValue?: string) {
  if (!rawValue) {
    return DEFAULT_ITEM_PRICES;
  }

  const values = rawValue.split(",").map((value) => Number(value.trim()));
  if (
    values.length !== DEFAULT_ITEM_PRICES.length ||
    values.some((value) => !Number.isInteger(value) || value < 0)
  ) {
    throw new Error("Expected --prices with four non-negative integers.");
  }

  return values;
}

export function loadProvider(args: CliArgs) {
  const walletPath =
    readStringArg(args, "wallet") ??
    process.env.ANCHOR_WALLET ??
    path.join(os.homedir(), ".config/solana/id.json");
  const rpcUrl =
    readStringArg(args, "url") ??
    process.env.ANCHOR_PROVIDER_URL ??
    "http://127.0.0.1:8899";
  const secret = JSON.parse(fs.readFileSync(walletPath, "utf8")) as number[];
  const keypair = Keypair.fromSecretKey(Uint8Array.from(secret));
  const wallet = new anchor.Wallet(keypair);
  const provider = new anchor.AnchorProvider(
    new anchor.web3.Connection(rpcUrl, "confirmed"),
    wallet,
    { commitment: "confirmed", preflightCommitment: "confirmed" }
  );

  anchor.setProvider(provider);

  return provider;
}

export async function assertRpcAvailable(provider: anchor.AnchorProvider) {
  try {
    await provider.connection.getVersion();
  } catch (error) {
    const rpcUrl = provider.connection.rpcEndpoint;
    throw new Error(
      [
        `RPC is unreachable: ${rpcUrl}`,
        "Start a validator first with `yarn localnet` or pass `--url <RPC_URL>`.",
        `Original error: ${error}`,
      ].join("\n")
    );
  }
}

export function loadPrograms(provider: anchor.AnchorProvider): LoadedPrograms {
  return {
    crafting: new Program(craftingIdl as Crafting, provider),
    itemNft: new Program(itemNftIdl as ItemNft, provider),
    magicToken: new Program(magicTokenIdl as MagicToken, provider),
    marketplace: new Program(marketplaceIdl as Marketplace, provider),
    resourceManager: new Program(
      resourceManagerIdl as ResourceManager,
      provider
    ),
    search: new Program(searchIdl as Search, provider),
  };
}

export function getGameConfigPda(programId: PublicKey) {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("game_config")],
    programId
  )[0];
}

export function getPlayerPda(owner: PublicKey, programId: PublicKey) {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("player"), owner.toBuffer()],
    programId
  )[0];
}

export function getItemMetadataPda(itemMint: PublicKey, programId: PublicKey) {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("item_metadata"), itemMint.toBuffer()],
    programId
  )[0];
}

export function getMetadataPda(itemMint: PublicKey) {
  return PublicKey.findProgramAddressSync(
    [
      Buffer.from("metadata"),
      TOKEN_METADATA_PROGRAM_ID.toBuffer(),
      itemMint.toBuffer(),
    ],
    TOKEN_METADATA_PROGRAM_ID
  )[0];
}

export function getMasterEditionPda(itemMint: PublicKey) {
  return PublicKey.findProgramAddressSync(
    [
      Buffer.from("metadata"),
      TOKEN_METADATA_PROGRAM_ID.toBuffer(),
      itemMint.toBuffer(),
      Buffer.from("edition"),
    ],
    TOKEN_METADATA_PROGRAM_ID
  )[0];
}

export function getMagicTokenAuthorityPda(programId: PublicKey) {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("magic_token_authority")],
    programId
  )[0];
}

export function getMarketplaceAuthorityPda(programId: PublicKey) {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("marketplace_authority")],
    programId
  )[0];
}

export async function allowAlreadyProcessed(
  transactionPromise: Promise<unknown>
) {
  try {
    await transactionPromise;
  } catch (error) {
    if (`${error}`.includes("already been processed")) {
      return;
    }

    throw error;
  }
}

export async function ensureToken2022Ata(
  provider: anchor.AnchorProvider,
  mint: PublicKey,
  owner: PublicKey
) {
  const ata = getAssociatedTokenAddressSync(
    mint,
    owner,
    false,
    TOKEN_2022_PROGRAM_ID,
    ASSOCIATED_TOKEN_PROGRAM_ID
  );

  await allowAlreadyProcessed(
    createAssociatedTokenAccountIdempotent(
      provider.connection,
      (provider.wallet as anchor.Wallet).payer,
      mint,
      owner,
      undefined,
      TOKEN_2022_PROGRAM_ID,
      ASSOCIATED_TOKEN_PROGRAM_ID
    )
  );

  return ata;
}

export async function ensureTokenAta(
  provider: anchor.AnchorProvider,
  mint: PublicKey,
  owner: PublicKey
) {
  const ata = getAssociatedTokenAddressSync(
    mint,
    owner,
    false,
    TOKEN_PROGRAM_ID,
    ASSOCIATED_TOKEN_PROGRAM_ID
  );

  await allowAlreadyProcessed(
    createAssociatedTokenAccountIdempotent(
      provider.connection,
      (provider.wallet as anchor.Wallet).payer,
      mint,
      owner,
      undefined,
      TOKEN_PROGRAM_ID,
      ASSOCIATED_TOKEN_PROGRAM_ID
    )
  );

  return ata;
}

export async function fetchGameConfig(programs: LoadedPrograms): Promise<{
  address: PublicKey;
  account: Awaited<
    ReturnType<typeof programs.resourceManager.account.gameConfig.fetch>
  >;
}> {
  const gameConfig = getGameConfigPda(programs.resourceManager.programId);
  const account = await programs.resourceManager.account.gameConfig.fetch(
    gameConfig
  );

  return { address: gameConfig, account };
}

export async function ensurePlayer(
  programs: LoadedPrograms,
  provider: anchor.AnchorProvider
) {
  const player = getPlayerPda(
    provider.wallet.publicKey,
    programs.search.programId
  );

  try {
    await programs.search.account.player.fetch(player);
  } catch (_error) {
    await allowAlreadyProcessed(
      programs.search.methods
        .initializePlayer()
        .accountsStrict({
          owner: provider.wallet.publicKey,
          player,
          systemProgram: anchor.web3.SystemProgram.programId,
        })
        .rpc()
    );
  }

  return player;
}

export async function ensureResourceAccounts(
  provider: anchor.AnchorProvider,
  resourceMints: PublicKey[],
  owner: PublicKey
) {
  return Promise.all(
    resourceMints.map((mint) => ensureToken2022Ata(provider, mint, owner))
  );
}

export function resourceRemainingAccounts(
  resourceMints: PublicKey[],
  tokenAccounts: PublicKey[]
) {
  return [
    ...resourceMints.map((pubkey) => ({
      pubkey,
      isSigner: false,
      isWritable: true,
    })),
    ...tokenAccounts.map((pubkey) => ({
      pubkey,
      isSigner: false,
      isWritable: true,
    })),
  ];
}

export async function fetchBalances(
  provider: anchor.AnchorProvider,
  tokenAccounts: PublicKey[],
  tokenProgram = TOKEN_2022_PROGRAM_ID
) {
  return Promise.all(
    tokenAccounts.map((account) =>
      getAccount(provider.connection, account, undefined, tokenProgram)
    )
  );
}

export function printKeyValue(label: string, value: string | number | BN) {
  console.log(`${label}: ${value.toString()}`);
}
