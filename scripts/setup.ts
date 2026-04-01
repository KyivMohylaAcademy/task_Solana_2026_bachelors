import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import {
  Keypair,
  PublicKey,
  SystemProgram,
  Transaction,
  sendAndConfirmTransaction,
} from "@solana/web3.js";
import {
  TOKEN_2022_PROGRAM_ID,
  createInitializeMintInstruction,
  createInitializeMetadataPointerInstruction,
  getMintLen,
  ExtensionType,
} from "@solana/spl-token";
import { ResourceManager } from "../target/types/resource_manager";
import { MagicToken } from "../target/types/magic_token";
import { ItemNft } from "../target/types/item_nft";
import { Marketplace } from "../target/types/marketplace";

/**
 * One-time chain bootstrap for the game: creates PDAs, Token-2022 resource mints with metadata,
 * the MagicToken economy mint, and wires `GameConfig` so Search/Crafting/Marketplace agree on mints and prices.
 *
 * Run after deploy (with the same admin wallet as `ANCHOR_WALLET`) so localnet/devnet has a consistent world state.
 *
 * Setup sequence:
 * 1. **ResourceAuthority PDA** — Anchor account the resource_manager program uses as mint authority for fungible resources.
 * 2. **Six resource mints (Token-2022)** — Each mint gets MetadataPointer (metadata lives on the mint account) plus on-chain
 *    registration via `createResourceMint` so the game knows symbol/name/URI per index.
 * 3. **MagicToken** — New mint with metadata pointer + `initializeAuthority` + `initializeMetadata`; marketplace pays players in this SPL token.
 * 4. **ItemNftAuthority PDA** — Required before crafting can mint item NFTs under program control.
 * 5. **GameConfig** — Marketplace root config: the six resource mint pubkeys, MagicToken mint, and per-item sale prices (MagicToken units).
 */

const RESOURCE_NAMES = ["Wood", "Iron", "Gold", "Leather", "Stone", "Diamond"];
const RESOURCE_SYMBOLS = ["WOOD", "IRON", "GOLD", "LEATHER", "STONE", "DIAMOND"];

/**
 * Executes the five setup phases in order; safe to re-run where programs use idempotent init or where failures are caught
 * (e.g. authority PDAs already exist).
 */
async function main() {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const resourceManagerProgram = anchor.workspace.ResourceManager as Program<ResourceManager>;
  const magicTokenProgram = anchor.workspace.MagicToken as Program<MagicToken>;
  const itemNftProgram = anchor.workspace.ItemNft as Program<ItemNft>;
  const marketplaceProgram = anchor.workspace.Marketplace as Program<Marketplace>;

  const admin = provider.wallet as anchor.Wallet;
  console.log("Admin:", admin.publicKey.toBase58());

  // Deterministic addresses every program uses; must match seeds in on-chain `#[account(seeds = ...)]`.
  const [resourceAuthorityPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("resource_authority")],
    resourceManagerProgram.programId
  );
  const [magicAuthorityPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("magic_token_authority")],
    magicTokenProgram.programId
  );
  const [itemAuthorityPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("item_nft_authority")],
    itemNftProgram.programId
  );
  const [gameConfigPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("game_config")],
    marketplaceProgram.programId
  );

  // --- Step 1: ResourceAuthority PDA ---
  // Funds and creates the PDA that will sign mints/burns for fungible resources; skip error if a previous run already inited.
  console.log("\n--- Initializing Resource Authority ---");
  try {
    await resourceManagerProgram.methods
      .initializeAuthority()
      .accounts({ admin: admin.publicKey })
      .rpc();
    console.log("Resource Authority PDA:", resourceAuthorityPda.toBase58());
  } catch (e: any) {
    console.log("Resource Authority already initialized");
  }

  // --- Step 2: Six Token-2022 resource mints + on-chain metadata ---
  // Raw SPL path: allocate mint account under Token-2022, point metadata at the mint, set decimals 0 and freeze authority none.
  // Then `createResourceMint` links mint index `i` to `resource_mint` PDA state the programs read at runtime.
  console.log("\n--- Creating Resource Mints ---");
  const resourceMints: PublicKey[] = [];
  for (let i = 0; i < 6; i++) {
    const mintKeypair = Keypair.generate();

    const extensions = [ExtensionType.MetadataPointer];
    const mintLen = getMintLen(extensions);
    // Extra 256 bytes headroom for metadata blob stored via the pointer extension.
    const lamports = await provider.connection.getMinimumBalanceForRentExemption(mintLen + 256);

    const tx = new Transaction().add(
      SystemProgram.createAccount({
        fromPubkey: admin.publicKey,
        newAccountPubkey: mintKeypair.publicKey,
        space: mintLen,
        lamports,
        programId: TOKEN_2022_PROGRAM_ID,
      }),
      // Authority that can update metadata is the program’s resource authority; metadata account is the mint itself.
      createInitializeMetadataPointerInstruction(
        mintKeypair.publicKey,
        resourceAuthorityPda,
        mintKeypair.publicKey,
        TOKEN_2022_PROGRAM_ID
      ),
      createInitializeMintInstruction(
        mintKeypair.publicKey,
        0,
        resourceAuthorityPda,
        null,
        TOKEN_2022_PROGRAM_ID
      )
    );
    await sendAndConfirmTransaction(provider.connection, tx, [(admin as any).payer, mintKeypair]);

    const resourceMintInfoPda = PublicKey.findProgramAddressSync(
      [Buffer.from("resource_mint"), Buffer.from([i])],
      resourceManagerProgram.programId
    )[0];

    await resourceManagerProgram.methods
      .createResourceMint(i, RESOURCE_NAMES[i], RESOURCE_SYMBOLS[i], `https://cossack.game/resources/${i}`)
      .accounts({
        mint: mintKeypair.publicKey,
        resourceMintInfo: resourceMintInfoPda,
        admin: admin.publicKey,
      })
      .rpc();

    resourceMints.push(mintKeypair.publicKey);
    console.log(`  ${RESOURCE_NAMES[i]} (${RESOURCE_SYMBOLS[i]}): ${mintKeypair.publicKey.toBase58()}`);
  }

  // --- Step 3: MagicToken mint, program authority, and token metadata ---
  // Same Token-2022 + MetadataPointer pattern as resources, then magic_token program owns mint authority via its PDA.
  console.log("\n--- Creating MagicToken ---");
  const magicMintKeypair = Keypair.generate();
  const extensions = [ExtensionType.MetadataPointer];
  const mintLen = getMintLen(extensions);
  const lamports = await provider.connection.getMinimumBalanceForRentExemption(mintLen + 256);

  const magicTx = new Transaction().add(
    SystemProgram.createAccount({
      fromPubkey: admin.publicKey,
      newAccountPubkey: magicMintKeypair.publicKey,
      space: mintLen,
      lamports,
      programId: TOKEN_2022_PROGRAM_ID,
    }),
    createInitializeMetadataPointerInstruction(
      magicMintKeypair.publicKey,
      magicAuthorityPda,
      magicMintKeypair.publicKey,
      TOKEN_2022_PROGRAM_ID
    ),
    createInitializeMintInstruction(
      magicMintKeypair.publicKey,
      0,
      magicAuthorityPda,
      null,
      TOKEN_2022_PROGRAM_ID
    )
  );
  await sendAndConfirmTransaction(provider.connection, magicTx, [(admin as any).payer, magicMintKeypair]);

  // Binds the new mint to `magic_token_authority` PDA; marketplace program is the only
  // program authorized to call `mint_magic_token` via CPI.
  await magicTokenProgram.methods
    .initializeAuthority(marketplaceProgram.programId)
    .accounts({
      mint: magicMintKeypair.publicKey,
      admin: admin.publicKey,
    })
    .rpc();

  await magicTokenProgram.methods
    .initializeMetadata("MagicToken", "MAGIC", "https://cossack.game/magic")
    .accounts({
      admin: admin.publicKey,
    })
    .rpc();
  console.log("MagicToken Mint:", magicMintKeypair.publicKey.toBase58());

  // --- Step 4: ItemNftAuthority PDA ---
  // Crafting/item_nft instructions expect this account; second run hits the catch branch.
  console.log("\n--- Initializing Item NFT Authority ---");
  try {
    await itemNftProgram.methods
      .initializeAuthority()
      .accounts({ admin: admin.publicKey })
      .rpc();
    console.log("Item Authority PDA:", itemAuthorityPda.toBase58());
  } catch (e: any) {
    console.log("Item Authority already initialized");
  }

  // --- Step 5: GameConfig on marketplace ---
  // Single source of truth for `resourceMints`, MagicToken mint, and NPC buy prices; demo/tests fetch this account.
  console.log("\n--- Initializing Game Config ---");
  const itemPrices = [
    new anchor.BN(10), // Cossack Saber
    new anchor.BN(15), // Elder's Staff
    new anchor.BN(20), // Charakternyk Armor
    new anchor.BN(25), // Battle Bracelet
  ];

  await marketplaceProgram.methods
    .initializeGameConfig(
      resourceMints as any,
      magicMintKeypair.publicKey,
      itemPrices as any
    )
    .accounts({
      admin: admin.publicKey,
    })
    .rpc();
  console.log("Game Config PDA:", gameConfigPda.toBase58());

  // Recap for .env, tests, or docs: program IDs plus every mint players and scripts must reference.
  console.log("\n========== SETUP COMPLETE ==========");
  console.log("Program IDs:");
  console.log(`  resource_manager: ${resourceManagerProgram.programId.toBase58()}`);
  console.log(`  magic_token:      ${magicTokenProgram.programId.toBase58()}`);
  console.log(`  item_nft:         ${itemNftProgram.programId.toBase58()}`);
  console.log(`  search:           ${(anchor.workspace.Search as Program).programId.toBase58()}`);
  console.log(`  crafting:         ${(anchor.workspace.Crafting as Program).programId.toBase58()}`);
  console.log(`  marketplace:      ${marketplaceProgram.programId.toBase58()}`);
  console.log("\nMint Addresses:");
  for (let i = 0; i < 6; i++) {
    console.log(`  ${RESOURCE_SYMBOLS[i]}: ${resourceMints[i].toBase58()}`);
  }
  console.log(`  MAGIC: ${magicMintKeypair.publicKey.toBase58()}`);
}

main().catch(console.error);
