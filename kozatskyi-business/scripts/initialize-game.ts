import { BN } from "@coral-xyz/anchor";
import { Keypair } from "@solana/web3.js";
import { TOKEN_2022_PROGRAM_ID } from "@solana/spl-token";

import {
  assertRpcAvailable,
  fetchGameConfig,
  getGameConfigPda,
  getMagicTokenAuthorityPda,
  loadPrograms,
  loadProvider,
  parseArgs,
  parsePriceList,
  printKeyValue,
  usageAndExit,
} from "./common";

async function main() {
  const args = parseArgs();
  if (args.help) {
    usageAndExit([
      "Usage: yarn script:initialize-game [--prices 10,20,30,40] [--url RPC_URL] [--wallet PATH]",
      "Initializes GameConfig and all Token-2022 mints if they do not exist yet.",
    ]);
  }

  const provider = loadProvider(args);
  await assertRpcAvailable(provider);
  const programs = loadPrograms(provider);
  const gameConfig = getGameConfigPda(programs.resourceManager.programId);

  try {
    const existing = await fetchGameConfig(programs);
    console.log("Game is already initialized.");
    printKeyValue("GameConfig", existing.address.toBase58());
    existing.account.resourceMints.forEach((mint, index) => {
      printKeyValue(`ResourceMint[${index}]`, mint.toBase58());
    });
    printKeyValue("MagicTokenMint", existing.account.magicTokenMint.toBase58());
    return;
  } catch (_error) {
    // Continue with initialization when the PDA is absent.
  }

  const prices = parsePriceList(
    typeof args.prices === "string" ? args.prices : undefined
  );
  const woodMint = Keypair.generate();
  const ironMint = Keypair.generate();
  const goldMint = Keypair.generate();
  const leatherMint = Keypair.generate();
  const stoneMint = Keypair.generate();
  const diamondMint = Keypair.generate();
  const magicTokenMint = Keypair.generate();
  const magicTokenAuthority = getMagicTokenAuthorityPda(
    programs.magicToken.programId
  );

  await programs.resourceManager.methods
    .initializeGame(prices.map((value) => new BN(value)))
    .accountsStrict({
      admin: provider.wallet.publicKey,
      gameConfig,
      woodMint: woodMint.publicKey,
      ironMint: ironMint.publicKey,
      goldMint: goldMint.publicKey,
      leatherMint: leatherMint.publicKey,
      stoneMint: stoneMint.publicKey,
      diamondMint: diamondMint.publicKey,
      magicTokenMint: magicTokenMint.publicKey,
      magicTokenAuthority,
      magicTokenProgram: programs.magicToken.programId,
      tokenProgram: TOKEN_2022_PROGRAM_ID,
      systemProgram: anchor.web3.SystemProgram.programId,
    })
    .signers([
      woodMint,
      ironMint,
      goldMint,
      leatherMint,
      stoneMint,
      diamondMint,
      magicTokenMint,
    ])
    .rpc();

  const initialized = await fetchGameConfig(programs);
  console.log("Game initialized.");
  printKeyValue("Admin", provider.wallet.publicKey.toBase58());
  printKeyValue("GameConfig", initialized.address.toBase58());
  initialized.account.resourceMints.forEach((mint, index) => {
    printKeyValue(`ResourceMint[${index}]`, mint.toBase58());
  });
  printKeyValue(
    "MagicTokenMint",
    initialized.account.magicTokenMint.toBase58()
  );
}

import * as anchor from "@coral-xyz/anchor";

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
