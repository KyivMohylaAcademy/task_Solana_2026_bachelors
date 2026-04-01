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
  getMintLen,
  ExtensionType,
  createInitializeMetadataPointerInstruction,
} from "@solana/spl-token";
import { assert } from "chai";
import { MagicToken } from "../../../target/types/magic_token";
import { Marketplace } from "../../../target/types/marketplace";
import { state } from "../../shared_state";

/**
 * Tests MagicToken authority initialization and on-chain metadata setup for the game mint.
 */
describe("Magic Token — Initialize", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.MagicToken as Program<MagicToken>;
  const marketplaceProgram = anchor.workspace.Marketplace as Program<Marketplace>;
  const admin = provider.wallet as anchor.Wallet;

  before(async () => {
    [state.magicAuthorityPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("magic_token_authority")],
      program.programId
    );

    const existingAuth = await provider.connection.getAccountInfo(state.magicAuthorityPda);
    if (existingAuth) {
      const authority = await program.account.magicTokenAuthority.fetch(state.magicAuthorityPda);
      state.magicTokenMint = { publicKey: authority.mint };
      return;
    }

    state.magicTokenMint = Keypair.generate();

    const extensions = [ExtensionType.MetadataPointer];
    const mintLen = getMintLen(extensions);
    const lamports = await provider.connection.getMinimumBalanceForRentExemption(mintLen + 256);
    const tx = new Transaction().add(
      SystemProgram.createAccount({
        fromPubkey: admin.publicKey,
        newAccountPubkey: (state.magicTokenMint as Keypair).publicKey,
        space: mintLen,
        lamports,
        programId: TOKEN_2022_PROGRAM_ID,
      }),
      createInitializeMetadataPointerInstruction(
        (state.magicTokenMint as Keypair).publicKey, state.magicAuthorityPda!, (state.magicTokenMint as Keypair).publicKey, TOKEN_2022_PROGRAM_ID
      ),
      createInitializeMintInstruction(
        (state.magicTokenMint as Keypair).publicKey, 0, state.magicAuthorityPda!, null, TOKEN_2022_PROGRAM_ID
      )
    );
    await sendAndConfirmTransaction(provider.connection, tx, [(admin as any).payer, state.magicTokenMint as Keypair]);
  });

  it("initializes the magic token authority", async () => {
    const existing = await provider.connection.getAccountInfo(state.magicAuthorityPda!);
    if (existing) {
      const authority = await program.account.magicTokenAuthority.fetch(state.magicAuthorityPda!);
      assert.ok(authority.admin.equals(admin.publicKey));
      assert.ok(authority.mint.equals(state.magicTokenMint!.publicKey));
      assert.ok(authority.authorizedMinter.equals(marketplaceProgram.programId));
      return;
    }

    await program.methods
      .initializeAuthority(marketplaceProgram.programId)
      .accounts({
        mint: state.magicTokenMint!.publicKey,
        admin: admin.publicKey,
      })
      .rpc();

    const authority = await program.account.magicTokenAuthority.fetch(state.magicAuthorityPda!);
    assert.ok(authority.admin.equals(admin.publicKey));
    assert.ok(authority.mint.equals(state.magicTokenMint!.publicKey));
    assert.ok(authority.authorizedMinter.equals(marketplaceProgram.programId));
  });

  it("initializes metadata on MagicToken mint", async () => {
    try {
      await program.methods
        .initializeMetadata("MagicToken", "MAGIC", "https://cossack.game/magic")
        .accounts({
          admin: admin.publicKey,
        })
        .rpc();
    } catch (err: any) {
      if (err.toString().includes("already initialized")) return;
      throw err;
    }
  });
});
