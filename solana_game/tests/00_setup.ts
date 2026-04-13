import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import * as splToken from "@solana/spl-token";
import { Keypair, PublicKey, SystemProgram, sendAndConfirmTransaction } from "@solana/web3.js";
import { ResourceManager } from "../target/types/resource_manager";
import { Search } from "../target/types/search";
import { Crafting } from "../target/types/crafting";
import { Marketplace } from "../target/types/marketplace";

import {
  SEARCH_ID, CRAFTING_ID, MARKETPLACE_ID,
  findGameConfig, findResourceMintAuth, findMagicMintAuth,
} from "./helpers/pdas";
import { airdrop } from "./helpers/utils";
import { ctx } from "./helpers/ctx";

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
    connection,
    payer,
    mintKp.publicKey,
    payer.publicKey,
    payer,
    name, symbol, uri,
    [],
    { commitment: "confirmed" },
    splToken.TOKEN_2022_PROGRAM_ID,
  );

  await splToken.setAuthority(
    connection,
    payer,
    mintKp.publicKey,
    payer,
    splToken.AuthorityType.MintTokens,
    finalMintAuthority,
    [],
    { commitment: "confirmed" },
    splToken.TOKEN_2022_PROGRAM_ID,
  );

  return mintKp.publicKey;
}

before("global: init provider, create mints, bootstrap game", async () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const connection = provider.connection;

  ctx.rmProgram = anchor.workspace.ResourceManager as Program<ResourceManager>;
  ctx.srProgram = anchor.workspace.Search as Program<Search>;
  ctx.crProgram = anchor.workspace.Crafting as Program<Crafting>;
  ctx.mpProgram = anchor.workspace.Marketplace as Program<Marketplace>;

  ctx.admin  = Keypair.generate();
  ctx.player = Keypair.generate();
  ctx.buyer  = Keypair.generate();

  await Promise.all([
    airdrop(connection, ctx.admin.publicKey,  10e9),
    airdrop(connection, ctx.player.publicKey, 10e9),
    airdrop(connection, ctx.buyer.publicKey,  10e9),
  ]);

  [ctx.gameConfigPda] = findGameConfig();

  const RESOURCE_METADATA = [
    { name: "Дерево", symbol: "WOOD"    },
    { name: "Залізо", symbol: "IRON"    },
    { name: "Золото", symbol: "GOLD"    },
    { name: "Шкіра",  symbol: "LEATHER" },
    { name: "Камінь", symbol: "STONE"   },
    { name: "Алмаз",  symbol: "DIAMOND" },
  ];
  ctx.resourceMints = [];
  for (let i = 0; i < 6; i++) {
    const [mintAuthPda] = findResourceMintAuth(i);
    const { name, symbol } = RESOURCE_METADATA[i];
    const mint = await createMintWithMetadata(
      connection, ctx.admin, mintAuthPda, 0, name, symbol, ""
    );
    ctx.resourceMints.push(mint);
  }

  const [magicMintAuthPda] = findMagicMintAuth();
  ctx.magicTokenMint = await createMintWithMetadata(
    connection, ctx.admin, magicMintAuthPda, 0, "MagicToken", "MAGIC", ""
  );

  await ctx.rmProgram.methods.initializeGame()
    .accounts({ admin: ctx.admin.publicKey, gameConfig: ctx.gameConfigPda, systemProgram: SystemProgram.programId })
    .signers([ctx.admin])
    .rpc();

  await ctx.rmProgram.methods.registerPrograms(SEARCH_ID, CRAFTING_ID, MARKETPLACE_ID)
    .accounts({ admin: ctx.admin.publicKey, gameConfig: ctx.gameConfigPda })
    .signers([ctx.admin])
    .rpc();

  for (let i = 0; i < 6; i++) {
    await ctx.rmProgram.methods.registerResourceMint(i)
      .accounts({ admin: ctx.admin.publicKey, gameConfig: ctx.gameConfigPda, mint: ctx.resourceMints[i] })
      .signers([ctx.admin])
      .rpc();
  }

  await ctx.rmProgram.methods.registerMagicTokenMint()
    .accounts({ admin: ctx.admin.publicKey, gameConfig: ctx.gameConfigPda, mint: ctx.magicTokenMint })
    .signers([ctx.admin])
    .rpc();

  ctx.playerResourceAtas = [];
  for (let i = 0; i < 6; i++) {
    const addr = await splToken.createAssociatedTokenAccountIdempotent(
      connection, ctx.player, ctx.resourceMints[i], ctx.player.publicKey,
      { commitment: "confirmed" }, splToken.TOKEN_2022_PROGRAM_ID
    );
    ctx.playerResourceAtas.push(addr);
  }

  ctx.playerMagicAta = await splToken.createAssociatedTokenAccountIdempotent(
    connection, ctx.player, ctx.magicTokenMint, ctx.player.publicKey,
    { commitment: "confirmed" }, splToken.TOKEN_2022_PROGRAM_ID
  );
});
