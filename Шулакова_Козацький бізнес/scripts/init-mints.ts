import * as anchor from "@coral-xyz/anchor";
import {
  ExtensionType,
  TOKEN_2022_PROGRAM_ID,
  createInitializeMetadataPointerInstruction,
  createInitializeMintInstruction,
  getMintLen,
  tokenMetadataInitializeWithRentTransfer,
} from "@solana/spl-token";
import {
  Keypair,
  PublicKey,
  SystemProgram,
  Transaction,
  sendAndConfirmTransaction,
} from "@solana/web3.js";

const RESOURCE_MANAGER_PROGRAM_ID = new PublicKey(
  "G5AyDeysXW9aZohFtEH37M1TavtqgysnStJhkQVCNxtK",
);
const MAGIC_TOKEN_PROGRAM_ID = new PublicKey(
  "EApme71CfjrdH4UEsTRwKVvCyoKDqTbByurUvZSvmp7U",
);

const RESOURCE_DEFINITIONS = [
  { name: "Дерево", symbol: "WOOD", slug: "wood" },
  { name: "Залізо", symbol: "IRON", slug: "iron" },
  { name: "Золото", symbol: "GOLD", slug: "gold" },
  { name: "Шкіра", symbol: "LEATHER", slug: "leather" },
  { name: "Камінь", symbol: "STONE", slug: "stone" },
  { name: "Алмаз", symbol: "DIAMOND", slug: "diamond" },
] as const;

function readPayer(provider: anchor.AnchorProvider): Keypair {
  const payer = (provider.wallet as unknown as { payer?: Keypair }).payer;
  if (!payer) {
    throw new Error(
      "Wallet payer keypair is required (AnchorProvider.env with local keypair).",
    );
  }
  return payer;
}

async function createToken2022MintWithMetadata(
  connection: anchor.web3.Connection,
  payer: Keypair,
  mintAuthority: PublicKey,
  updateAuthority: PublicKey,
  name: string,
  symbol: string,
  uri: string,
): Promise<PublicKey> {
  const mint = Keypair.generate();
  const mintLen = getMintLen([ExtensionType.MetadataPointer]);
  const lamports = await connection.getMinimumBalanceForRentExemption(mintLen);

  const tx = new Transaction().add(
    SystemProgram.createAccount({
      fromPubkey: payer.publicKey,
      newAccountPubkey: mint.publicKey,
      space: mintLen,
      lamports,
      programId: TOKEN_2022_PROGRAM_ID,
    }),
    createInitializeMetadataPointerInstruction(
      mint.publicKey,
      updateAuthority,
      mint.publicKey,
      TOKEN_2022_PROGRAM_ID,
    ),
    createInitializeMintInstruction(
      mint.publicKey,
      0,
      mintAuthority,
      null,
      TOKEN_2022_PROGRAM_ID,
    ),
  );

  await sendAndConfirmTransaction(connection, tx, [payer, mint], {
    commitment: "confirmed",
  });

  await tokenMetadataInitializeWithRentTransfer(
    connection,
    payer,
    mint.publicKey,
    updateAuthority,
    mintAuthority,
    name,
    symbol,
    uri,
    [],
    { commitment: "confirmed" },
    TOKEN_2022_PROGRAM_ID,
  );

  return mint.publicKey;
}

async function main() {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const connection = provider.connection;
  const payer = readPayer(provider);
  const metadataBaseUri =
    process.env.METADATA_BASE_URI ?? "https://example.com/kozatskyi-business";

  const [resourceAuthority] = PublicKey.findProgramAddressSync(
    [Buffer.from("resource-authority")],
    RESOURCE_MANAGER_PROGRAM_ID,
  );
  const [magicMintAuthority] = PublicKey.findProgramAddressSync(
    [Buffer.from("magic-mint-authority")],
    MAGIC_TOKEN_PROGRAM_ID,
  );

  const resourceMints: string[] = [];

  for (const resource of RESOURCE_DEFINITIONS) {
    const mint = await createToken2022MintWithMetadata(
      connection,
      payer,
      resourceAuthority,
      payer.publicKey,
      resource.name,
      resource.symbol,
      `${metadataBaseUri}/resources/${resource.slug}.json`,
    );
    resourceMints.push(mint.toBase58());
    console.log(`Created resource mint ${resource.symbol}: ${mint.toBase58()}`);
  }

  const magicMint = await createToken2022MintWithMetadata(
    connection,
    payer,
    magicMintAuthority,
    payer.publicKey,
    "Magic Token",
    "MAGIC",
    `${metadataBaseUri}/magic-token.json`,
  );

  console.log(`Created MagicToken mint: ${magicMint.toBase58()}`);
  console.log("\nUse these addresses in resource_manager.initialize_game:");
  console.log(
    JSON.stringify(
      {
        resourceMints,
        magicTokenMint: magicMint.toBase58(),
        authorities: {
          resourceAuthority: resourceAuthority.toBase58(),
          magicMintAuthority: magicMintAuthority.toBase58(),
        },
      },
      null,
      2,
    ),
  );
}

main().catch((error) => {
  const message = error instanceof Error ? error.message : String(error);
  console.error(message);
  process.exit(1);
});
