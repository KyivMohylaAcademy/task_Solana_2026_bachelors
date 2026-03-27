import * as anchor from "@coral-xyz/anchor";
import { BN, Program } from "@coral-xyz/anchor";
import {
  Keypair,
  PublicKey,
  SystemProgram,
  Transaction,
} from "@solana/web3.js";
import {
  createAssociatedTokenAccountIdempotent,
  getAssociatedTokenAddressSync,
  TOKEN_2022_PROGRAM_ID,
} from "@solana/spl-token";

import { ResourceManager } from "../target/types/resource_manager";

export const ITEM_PRICES = [new BN(10), new BN(20), new BN(30), new BN(40)];
type AnchorWalletWithPayer = anchor.Wallet & { payer: Keypair };

export function getGameConfigPda(programId: PublicKey): PublicKey {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("game_config")],
    programId
  )[0];
}

export function getMagicTokenAuthorityPda(programId: PublicKey): PublicKey {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("magic_token_authority")],
    programId
  )[0];
}

export function getMarketplaceAuthorityPda(programId: PublicKey): PublicKey {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("marketplace_authority")],
    programId
  )[0];
}

export async function initializeGameIfNeeded(
  provider: anchor.AnchorProvider,
  program: Program<ResourceManager>
) {
  const gameConfig = getGameConfigPda(program.programId);

  try {
    const account = await program.account.gameConfig.fetch(gameConfig);
    return { gameConfig, account };
  } catch (_error) {
    const payer = provider.wallet as AnchorWalletWithPayer;
    const woodMint = Keypair.generate();
    const ironMint = Keypair.generate();
    const goldMint = Keypair.generate();
    const leatherMint = Keypair.generate();
    const stoneMint = Keypair.generate();
    const diamondMint = Keypair.generate();
    const magicTokenMint = Keypair.generate();
    const magicTokenProgram = anchor.workspace.magicToken as Program;
    const magicTokenAuthority = getMagicTokenAuthorityPda(
      magicTokenProgram.programId
    );

    await program.methods
      .initializeGame(ITEM_PRICES)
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
        magicTokenProgram: magicTokenProgram.programId,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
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

    const account = await program.account.gameConfig.fetch(gameConfig);
    return { gameConfig, account, payer };
  }
}

export async function fundWallet(
  provider: anchor.AnchorProvider,
  recipient: PublicKey,
  lamports: number
) {
  const tx = new Transaction().add(
    SystemProgram.transfer({
      fromPubkey: provider.wallet.publicKey,
      toPubkey: recipient,
      lamports,
    })
  );
  await provider.sendAndConfirm(tx);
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

export async function createAtaAllowAlreadyProcessed(
  provider: anchor.AnchorProvider,
  payer: Keypair,
  mint: PublicKey,
  owner: PublicKey,
  tokenProgramId = TOKEN_2022_PROGRAM_ID
) {
  const ata = getAssociatedTokenAddressSync(mint, owner, false, tokenProgramId);

  await allowAlreadyProcessed(
    createAssociatedTokenAccountIdempotent(
      provider.connection,
      payer,
      mint,
      owner,
      undefined,
      tokenProgramId
    )
  );

  return ata;
}
