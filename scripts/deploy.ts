
import * as anchor from "@coral-xyz/anchor";
import { web3 } from "@coral-xyz/anchor";
import {
  TOKEN_2022_PROGRAM_ID,
  createMint,
  getOrCreateAssociatedTokenAccount,
} from "@solana/spl-token";
import * as fs from "fs";
import * as path from "path";

const RESOURCE_NAMES = ["WOOD", "IRON", "GOLD", "LEATHER", "STONE", "DIAMOND"];
const ITEM_PRICES    = [10, 20, 30, 40]; // in MagicToken units

async function main() {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const wallet     = provider.wallet as anchor.Wallet;
  const connection = provider.connection;

  console.log("\n═══════════════════════════════════════════");
  console.log("  Cossack Business — Devnet Deployment");
  console.log("═══════════════════════════════════════════\n");
  console.log(`Deployer: ${wallet.publicKey.toBase58()}`);

  const balance = await connection.getBalance(wallet.publicKey);
  console.log(`Balance: ${(balance / web3.LAMPORTS_PER_SOL).toFixed(2)} SOL\n`);

  // Load program IDLs
  const resourceManagerProgram = anchor.workspace.ResourceManager as anchor.Program;
  const magicTokenProgram      = anchor.workspace.MagicToken as anchor.Program;
  const searchProgram          = anchor.workspace.Search as anchor.Program;
  const craftingProgram        = anchor.workspace.Crafting as anchor.Program;
  const marketplaceProgram     = anchor.workspace.Marketplace as anchor.Program;
  const itemNftProgram         = anchor.workspace.ItemNft as anchor.Program;

  console.log("Program IDs:");
  console.log(`  resource_manager : ${resourceManagerProgram.programId.toBase58()}`);
  console.log(`  magic_token      : ${magicTokenProgram.programId.toBase58()}`);
  console.log(`  search           : ${searchProgram.programId.toBase58()}`);
  console.log(`  crafting         : ${craftingProgram.programId.toBase58()}`);
  console.log(`  marketplace      : ${marketplaceProgram.programId.toBase58()}`);
  console.log(`  item_nft         : ${itemNftProgram.programId.toBase58()}\n`);

  // ── 1. Create resource mints ──────────────────────────────────────────────
  const [mintAuthPda] = web3.PublicKey.findProgramAddressSync(
    [Buffer.from("mint_auth")],
    resourceManagerProgram.programId
  );

  console.log("Creating 6 resource mints (SPL Token-2022)...");
  const resourceMints: web3.PublicKey[] = [];

  for (let i = 0; i < 6; i++) {
    const mint = await createMint(
      connection,
      wallet.payer,
      mintAuthPda,
      null,
      0,
      undefined,
      undefined,
      TOKEN_2022_PROGRAM_ID
    );
    resourceMints.push(mint);
    console.log(`  [${RESOURCE_NAMES[i]}] ${mint.toBase58()}`);
  }

  // ── 2. Create MagicToken mint ─────────────────────────────────────────────
  const [magicMintAuth] = web3.PublicKey.findProgramAddressSync(
    [Buffer.from("magic_mint_auth")],
    magicTokenProgram.programId
  );

  console.log("\nCreating MagicToken mint (SPL Token-2022)...");
  const magicTokenMint = await createMint(
    connection,
    wallet.payer,
    magicMintAuth,
    null,
    0,
    undefined,
    undefined,
    TOKEN_2022_PROGRAM_ID
  );
  console.log(`  [MAGIC] ${magicTokenMint.toBase58()}`);

  // ── 3. Initialise GameConfig ──────────────────────────────────────────────
  const [gameConfigPda] = web3.PublicKey.findProgramAddressSync(
    [Buffer.from("game_config")],
    resourceManagerProgram.programId
  );

  console.log("\nInitialising GameConfig PDA...");
  await resourceManagerProgram.methods
    .initialiseGameConfig(
      resourceMints,
      magicTokenMint,
      ITEM_PRICES.map((p) => new anchor.BN(p))
    )
    .accounts({
      admin:        wallet.publicKey,
      gameConfig:   gameConfigPda,
      systemProgram: web3.SystemProgram.programId,
    })
    .rpc();
  console.log(`  GameConfig: ${gameConfigPda.toBase58()}`);

  // ── 4. Save deployment info ───────────────────────────────────────────────
  const deployInfo = {
    cluster: "devnet",
    deployedAt: new Date().toISOString(),
    deployer: wallet.publicKey.toBase58(),
    programs: {
      resource_manager: resourceManagerProgram.programId.toBase58(),
      magic_token:      magicTokenProgram.programId.toBase58(),
      search:           searchProgram.programId.toBase58(),
      crafting:         craftingProgram.programId.toBase58(),
      marketplace:      marketplaceProgram.programId.toBase58(),
      item_nft:         itemNftProgram.programId.toBase58(),
    },
    mints: {
      WOOD:     resourceMints[0].toBase58(),
      IRON:     resourceMints[1].toBase58(),
      GOLD:     resourceMints[2].toBase58(),
      LEATHER:  resourceMints[3].toBase58(),
      STONE:    resourceMints[4].toBase58(),
      DIAMOND:  resourceMints[5].toBase58(),
      MAGIC:    magicTokenMint.toBase58(),
    },
    pdas: {
      gameConfig:   gameConfigPda.toBase58(),
      mintAuthority: mintAuthPda.toBase58(),
      magicMintAuth: magicMintAuth.toBase58(),
    },
  };

  const outPath = path.join(__dirname, "..", "deployment.json");
  fs.writeFileSync(outPath, JSON.stringify(deployInfo, null, 2));

  console.log(`\nDeployment info saved to: deployment.json`);
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
