/**
 * Demo script that runs a full game loop with one player: register, search, mint resources, craft an item, sell on the marketplace.
 *
 * **Reusable player accounts — `getOrCreateKeypair` (`tests/helpers/keypair.ts`):**
 * - With `PLAYER_KEYPAIR` set to a Solana-style JSON keypair path, every run uses the same pubkey so Player PDAs, token balances,
 *   and cooldown state align with previous executions (especially on devnet).
 * - Without it, each process gets `Keypair.generate()` — fine for local validator where state is often reset anyway.
 *
 * **Game flow (matches the phases below in code order; numbered console steps are a shorter subset):**
 * 1. Create/load player keypair and ensure SOL via `safeAirdrop` (skips if already funded).
 * 2. Register player (`initializePlayer` → Player PDA on Search).
 * 3. Create ATAs for all six resource mints and MagicToken (Token-2022), idempotently.
 * 4. `searchResources` with remaining accounts; failures from cooldown are expected and caught.
 * 5. Admin `mintResource` calls top up inputs so crafting does not depend on search RNG.
 * 6. Craft Cossack Saber: new SPL mint + item ATA, Metaplex metadata PDA, `craftItem` burns resources and mints the NFT.
 * 7. `sellItem` burns the NFT and credits MagicToken to the player per `GameConfig` prices.
 */
import * as anchor from "@coral-xyz/anchor";
import { Program, BN } from "@coral-xyz/anchor";
import {
  Keypair,
  PublicKey,
  SystemProgram,
  Transaction,
  sendAndConfirmTransaction,
  LAMPORTS_PER_SOL,
} from "@solana/web3.js";
import {
  TOKEN_2022_PROGRAM_ID,
  TOKEN_PROGRAM_ID,
  createInitializeMintInstruction,
  createAssociatedTokenAccountInstruction,
  getAssociatedTokenAddressSync,
  getMintLen,
  getAccount,
} from "@solana/spl-token";
import { ResourceManager } from "../target/types/resource_manager";
import { MagicToken } from "../target/types/magic_token";
import { ItemNft } from "../target/types/item_nft";
import { Search } from "../target/types/search";
import { Crafting } from "../target/types/crafting";
import { Marketplace } from "../target/types/marketplace";
import { getOrCreateKeypair, safeAirdrop } from "../tests/helpers/keypair";

const TOKEN_METADATA_PROGRAM_ID = new PublicKey(
  "metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s"
);

/**
 * Loads programs from Anchor workspace, derives PDAs, fetches `GameConfig`, then runs the demo phases in sequence.
 * Requires a prior successful `scripts/setup.ts` so `gameConfig` and mints exist on-chain.
 */
async function main() {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const resourceManagerProgram = anchor.workspace.ResourceManager as Program<ResourceManager>;
  const magicTokenProgram = anchor.workspace.MagicToken as Program<MagicToken>;
  const itemNftProgram = anchor.workspace.ItemNft as Program<ItemNft>;
  const searchProgram = anchor.workspace.Search as Program<Search>;
  const craftingProgram = anchor.workspace.Crafting as Program<Crafting>;
  const marketplaceProgram = anchor.workspace.Marketplace as Program<Marketplace>;

  const admin = provider.wallet as anchor.Wallet;

  // Same pubkey every time when PLAYER_KEYPAIR is set; otherwise a fresh wallet each process (localnet-friendly).
  const player = getOrCreateKeypair();
  console.log("=== Cossack Business Demo ===");
  console.log(`Player: ${player.publicKey.toBase58()}`);

  // No-op if balance already ≥ 5 SOL (e.g. reused devnet wallet), avoiding redundant faucet calls.
  await safeAirdrop(provider.connection, player.publicKey, 5 * LAMPORTS_PER_SOL);
  console.log("Player funded with 5 SOL");

  // PDAs tied to program IDs and (for player) owner pubkey; must match on-chain seed derivations.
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
  const [playerPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("player"), player.publicKey.toBuffer()],
    searchProgram.programId
  );
  const [gameConfigPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("game_config")],
    marketplaceProgram.programId
  );

  // Written by setup script; avoids hardcoding mints in the demo client.
  const gameConfig = await marketplaceProgram.account.gameConfig.fetch(gameConfigPda);
  const resourceMints = gameConfig.resourceMints;
  const magicTokenMint = gameConfig.magicTokenMint;

  // Step 2 in conceptual flow: Player PDA on Search program (cooldown/search state anchor).
  console.log("\n--- Step 1: Register Player ---");
  try {
    await searchProgram.methods
      .initializePlayer()
      .accounts({ owner: player.publicKey })
      .signers([player])
      .rpc();
    console.log("Player registered!");
  } catch {
    console.log("Player already registered, skipping initialization.");
  }

  // Step 3: `allowOwnerOffCurve` true because owner is a standard wallet pubkey; Token-2022 program id for resource mints.
  console.log("\n--- Step 2: Create Token Accounts ---");
  for (let i = 0; i < 6; i++) {
    const ata = getAssociatedTokenAddressSync(resourceMints[i], player.publicKey, true, TOKEN_2022_PROGRAM_ID);
    try {
      await getAccount(provider.connection, ata, undefined, TOKEN_2022_PROGRAM_ID);
    } catch {
      const tx = new Transaction().add(
        createAssociatedTokenAccountInstruction(player.publicKey, ata, player.publicKey, resourceMints[i], TOKEN_2022_PROGRAM_ID)
      );
      await sendAndConfirmTransaction(provider.connection, tx, [player]);
    }
  }
  // MagicToken uses same Token-2022 program as resource mints from setup.
  const magicAta = getAssociatedTokenAddressSync(magicTokenMint, player.publicKey, true, TOKEN_2022_PROGRAM_ID);
  try {
    await getAccount(provider.connection, magicAta, undefined, TOKEN_2022_PROGRAM_ID);
  } catch {
    const tx = new Transaction().add(
      createAssociatedTokenAccountInstruction(player.publicKey, magicAta, player.publicKey, magicTokenMint, TOKEN_2022_PROGRAM_ID)
    );
    await sendAndConfirmTransaction(provider.connection, tx, [player]);
  }
  console.log("Token accounts created!");

  // Step 4: Anchor `remainingAccounts` — program mints into first three resource ATAs; order is mint then ATA per index.
  console.log("\n--- Step 3: Search for Resources ---");
  const searchRemaining = [];
  for (let i = 0; i < 3; i++) {
    searchRemaining.push({ pubkey: resourceMints[i], isSigner: false, isWritable: true });
    const ata = getAssociatedTokenAddressSync(resourceMints[i], player.publicKey, true, TOKEN_2022_PROGRAM_ID);
    searchRemaining.push({ pubkey: ata, isSigner: false, isWritable: true });
  }

  try {
    await searchProgram.methods
      .searchResources()
      .accounts({
        owner: player.publicKey,
      })
      .remainingAccounts(searchRemaining)
      .signers([player])
      .rpc();
    console.log("Search completed! 3 resources received.");
  } catch {
    console.log("Search skipped (cooldown active or already searched recently).");
  }

  // Step 5: Uses deploy wallet as authority from Anchor provider—convenient for localnet; tops up recipe inputs (Stone unused here).
  console.log("\n--- Step 4: Mint Resources for Crafting (Admin) ---");
  const resourcesToMint = [
    { id: 0, amount: 5, name: "WOOD" },
    { id: 1, amount: 10, name: "IRON" },
    { id: 2, amount: 5, name: "GOLD" },
    { id: 3, amount: 5, name: "LEATHER" },
    { id: 5, amount: 5, name: "DIAMOND" },
  ];

  for (const res of resourcesToMint) {
    const ata = getAssociatedTokenAddressSync(resourceMints[res.id], player.publicKey, true, TOKEN_2022_PROGRAM_ID);
    await resourceManagerProgram.methods
      .mintResource(new BN(res.amount))
      .accounts({
        mint: resourceMints[res.id],
        playerTokenAccount: ata,
      })
      .rpc();
    console.log(`  Minted ${res.amount} ${res.name}`);
  }

  // Sanity check before craft; shows cumulative search + admin mint amounts.
  console.log("\n--- Player Resource Balances ---");
  const resourceNames = ["WOOD", "IRON", "GOLD", "LEATHER", "STONE", "DIAMOND"];
  for (let i = 0; i < 6; i++) {
    const ata = getAssociatedTokenAddressSync(resourceMints[i], player.publicKey, true, TOKEN_2022_PROGRAM_ID);
    try {
      const account = await getAccount(provider.connection, ata, undefined, TOKEN_2022_PROGRAM_ID);
      console.log(`  ${resourceNames[i]}: ${account.amount}`);
    } catch {
      console.log(`  ${resourceNames[i]}: 0`);
    }
  }

  // Step 6: Item NFTs use legacy SPL Token program; mint authority is ItemNft PDA so only crafting can mint supply.
  console.log("\n--- Step 5: Craft Cossack Saber ---");
  console.log("  Recipe: 1 WOOD + 3 IRON + 1 LEATHER");

  const craftMint = Keypair.generate();
  const mintLen = getMintLen([]);
  const mintLamports = await provider.connection.getMinimumBalanceForRentExemption(mintLen);
  const createMintTx = new Transaction().add(
    SystemProgram.createAccount({
      fromPubkey: player.publicKey,
      newAccountPubkey: craftMint.publicKey,
      space: mintLen,
      lamports: mintLamports,
      programId: TOKEN_PROGRAM_ID,
    }),
    createInitializeMintInstruction(craftMint.publicKey, 0, itemAuthorityPda, null, TOKEN_PROGRAM_ID)
  );
  await sendAndConfirmTransaction(provider.connection, createMintTx, [player, craftMint]);

  // One NFT = balance 1 in this ATA; standard TOKEN_PROGRAM_ID ATA derivation.
  const playerItemAta = getAssociatedTokenAddressSync(craftMint.publicKey, player.publicKey, true, TOKEN_PROGRAM_ID);
  const ataCreateTx = new Transaction().add(
    createAssociatedTokenAccountInstruction(player.publicKey, playerItemAta, player.publicKey, craftMint.publicKey, TOKEN_PROGRAM_ID)
  );
  await sendAndConfirmTransaction(provider.connection, ataCreateTx, [player]);

  // Game-specific metadata account (item_nft) plus Metaplex Token Metadata PDA (fixed seeds + mint).
  const itemMetadataPda = PublicKey.findProgramAddressSync(
    [Buffer.from("item_metadata"), craftMint.publicKey.toBuffer()],
    itemNftProgram.programId
  )[0];
  const metadataPda = PublicKey.findProgramAddressSync(
    [Buffer.from("metadata"), TOKEN_METADATA_PROGRAM_ID.toBuffer(), craftMint.publicKey.toBuffer()],
    TOKEN_METADATA_PROGRAM_ID
  )[0];

  // Recipe inputs: WOOD, IRON, LEATHER — same mint/ATA pairing pattern as search remaining accounts.
  const craftRemaining = [];
  for (const resId of [0, 1, 3]) {
    craftRemaining.push({ pubkey: resourceMints[resId], isSigner: false, isWritable: true });
    const ata = getAssociatedTokenAddressSync(resourceMints[resId], player.publicKey, true, TOKEN_2022_PROGRAM_ID);
    craftRemaining.push({ pubkey: ata, isSigner: false, isWritable: true });
  }

  await craftingProgram.methods
    .craftItem(0, "https://cossack.game/items/0")
    .accounts({
      player: player.publicKey,
      itemMint: craftMint.publicKey,
      itemMetadata: itemMetadataPda,
      playerItemTokenAccount: playerItemAta,
      metadata: metadataPda,
    })
    .remainingAccounts(craftRemaining)
    .signers([player])
    .rpc();

  console.log("  Cossack Saber crafted! NFT Mint:", craftMint.publicKey.toBase58());

  // Step 7: Marketplace burns the item and CPI-mints MagicToken to seller; price index 0 matches Cossack Saber in GameConfig.
  console.log("\n--- Step 6: Sell Cossack Saber on Marketplace ---");

  const magicBefore = await getAccount(provider.connection, magicAta, undefined, TOKEN_2022_PROGRAM_ID);
  console.log(`  MagicToken balance before: ${magicBefore.amount}`);

  await marketplaceProgram.methods
    .sellItem()
    .accounts({
      seller: player.publicKey,
      itemMint: craftMint.publicKey,
      sellerItemTokenAccount: playerItemAta,
      magicTokenMint: magicTokenMint,
      sellerMagicTokenAccount: magicAta,
    })
    .signers([player])
    .rpc();

  const magicAfter = await getAccount(provider.connection, magicAta, undefined, TOKEN_2022_PROGRAM_ID);
  console.log(`  Item sold! MagicToken received: ${Number(magicAfter.amount) - Number(magicBefore.amount)}`);
  console.log(`  MagicToken balance after: ${magicAfter.amount}`);

  // Maps to the seven conceptual phases (keypair/airdrop → … → sell); console labels stay compact for readability.
  console.log("\n=== Demo Complete! ===");
  console.log("Full game loop executed successfully:");
  console.log("  1. Player registered");
  console.log("  2. Resources searched");
  console.log("  3. Resources minted");
  console.log("  4. Item crafted (Cossack Saber)");
  console.log("  5. Item sold on marketplace for MagicToken");
}

main().catch(console.error);
