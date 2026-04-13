/**
 * Initialize the game on-chain after a fresh deploy.
 *
 * Usage:
 *   yarn initialize
 *
 * Wallet (~/.config/solana/id.json) is used as the admin.
 * Set ANCHOR_PROVIDER_URL to target devnet or localnet.
 */
import * as anchor from "@coral-xyz/anchor";
import * as splToken from "@solana/spl-token";
import { Keypair, PublicKey, SystemProgram, sendAndConfirmTransaction } from "@solana/web3.js";

import {
  SEARCH_ID, CRAFTING_ID, MARKETPLACE_ID,
  findGameConfig, findResourceMintAuth, findMagicMintAuth,
} from "../tests/helpers/pdas";

const RESOURCE_METADATA = [
  { name: "Дерево", symbol: "WOOD"    },
  { name: "Залізо", symbol: "IRON"    },
  { name: "Золото", symbol: "GOLD"    },
  { name: "Шкіра",  symbol: "LEATHER" },
  { name: "Камінь", symbol: "STONE"   },
  { name: "Алмаз",  symbol: "DIAMOND" },
];

async function createMintWithMetadata(
  connection: anchor.web3.Connection,
  payer: Keypair,
  finalMintAuthority: PublicKey,
  decimals: number,
  name: string,
  symbol: string,
  uri: string,
): Promise<PublicKey> {
  const mintKp = Keypair.generate();
  const mintLen = splToken.getMintLen([splToken.ExtensionType.MetadataPointer]);
  const lamports = await connection.getMinimumBalanceForRentExemption(mintLen);

  const tx = new anchor.web3.Transaction().add(
    SystemProgram.createAccount({
      fromPubkey:       payer.publicKey,
      newAccountPubkey: mintKp.publicKey,
      space:            mintLen,
      lamports,
      programId:        splToken.TOKEN_2022_PROGRAM_ID,
    }),
    splToken.createInitializeMetadataPointerInstruction(
      mintKp.publicKey,
      payer.publicKey,
      mintKp.publicKey,
      splToken.TOKEN_2022_PROGRAM_ID,
    ),
    splToken.createInitializeMintInstruction(
      mintKp.publicKey,
      decimals,
      payer.publicKey,
      null,
      splToken.TOKEN_2022_PROGRAM_ID,
    ),
  );
  await sendAndConfirmTransaction(connection, tx, [payer, mintKp], { commitment: "confirmed" });

  await splToken.tokenMetadataInitializeWithRentTransfer(
    connection, payer, mintKp.publicKey, payer.publicKey, payer,
    name, symbol, uri, [], { commitment: "confirmed" }, splToken.TOKEN_2022_PROGRAM_ID,
  );

  await splToken.setAuthority(
    connection, payer, mintKp.publicKey, payer,
    splToken.AuthorityType.MintTokens, finalMintAuthority,
    [], { commitment: "confirmed" }, splToken.TOKEN_2022_PROGRAM_ID,
  );

  return mintKp.publicKey;
}

async function main() {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const connection = provider.connection;
  const admin = (provider.wallet as any).payer as Keypair;

  const rmProgram = anchor.workspace.ResourceManager as any;
  const [gameConfigPda] = findGameConfig();

  console.log("Admin:", admin.publicKey.toBase58());
  console.log("Cluster:", connection.rpcEndpoint);

  // Create resource mints
  console.log("\nCreating resource mints...");
  const resourceMints: PublicKey[] = [];
  for (let i = 0; i < 6; i++) {
    const [mintAuthPda] = findResourceMintAuth(i);
    const { name, symbol } = RESOURCE_METADATA[i];
    const mint = await createMintWithMetadata(connection, admin, mintAuthPda, 0, name, symbol, "");
    resourceMints.push(mint);
    console.log(`  [${i}] ${symbol}: ${mint.toBase58()}`);
  }

  // Create MagicToken mint
  console.log("\nCreating MagicToken mint...");
  const [magicMintAuthPda] = findMagicMintAuth();
  const magicTokenMint = await createMintWithMetadata(
    connection, admin, magicMintAuthPda, 0, "MagicToken", "MAGIC", ""
  );
  console.log("  MAGIC:", magicTokenMint.toBase58());

  // Initialize game
  console.log("\nInitializing game config...");
  await rmProgram.methods.initializeGame()
    .accounts({ admin: admin.publicKey, gameConfig: gameConfigPda, systemProgram: SystemProgram.programId })
    .rpc();

  // Register programs
  console.log("Registering programs...");
  await rmProgram.methods.registerPrograms(SEARCH_ID, CRAFTING_ID, MARKETPLACE_ID)
    .accounts({ admin: admin.publicKey, gameConfig: gameConfigPda })
    .rpc();

  // Register resource mints
  console.log("Registering resource mints...");
  for (let i = 0; i < 6; i++) {
    await rmProgram.methods.registerResourceMint(i)
      .accounts({ admin: admin.publicKey, gameConfig: gameConfigPda, mint: resourceMints[i] })
      .rpc();
  }

  // Register MagicToken mint
  console.log("Registering MagicToken mint...");
  await rmProgram.methods.registerMagicTokenMint()
    .accounts({ admin: admin.publicKey, gameConfig: gameConfigPda, mint: magicTokenMint })
    .rpc();

  console.log("\nGame initialized successfully.");
  console.log("GameConfig PDA:", gameConfigPda.toBase58());
}

main().catch((err) => { console.error(err); process.exit(1); });
