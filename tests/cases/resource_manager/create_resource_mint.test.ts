/**
 * Tests creation of all six game resource Token-2022 mints with on-chain metadata.
 * Each mint is registered via `createResourceMint` so the program links mint pubkey,
 * resource id, name, symbol, and URI to a `resource_mint` PDA.
 */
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
import { ResourceManager } from "../../../target/types/resource_manager";
import { state } from "../../shared_state";

/**
 * Pre-creates a Token-2022 mint account with the MetadataPointer extension so the
 * mint can hold pointer metadata before the Anchor program’s `createResourceMint`
 * instruction runs. Funds rent, sets mint authority to `authority`, and initializes
 * decimals to 0 with a frozen optional freeze authority of `null`.
 *
 * @param provider - Anchor provider (payer signs account creation).
 * @param mintKeypair - New mint keypair whose public key becomes the mint address.
 * @param authority - Mint authority pubkey (here, the resource authority PDA).
 */
async function createToken2022Mint(
  provider: anchor.AnchorProvider,
  mintKeypair: Keypair,
  authority: PublicKey
): Promise<void> {
  const admin = provider.wallet as anchor.Wallet;
  const extensions = [ExtensionType.MetadataPointer];
  const mintLen = getMintLen(extensions);
  // Extra 256 bytes reserved for metadata layout rent (beyond base mint size).
  const lamports = await provider.connection.getMinimumBalanceForRentExemption(mintLen + 256);
  const tx = new Transaction().add(
    SystemProgram.createAccount({
      fromPubkey: admin.publicKey,
      newAccountPubkey: mintKeypair.publicKey,
      space: mintLen,
      lamports,
      programId: TOKEN_2022_PROGRAM_ID,
    }),
    createInitializeMetadataPointerInstruction(
      mintKeypair.publicKey, authority, mintKeypair.publicKey, TOKEN_2022_PROGRAM_ID
    ),
    createInitializeMintInstruction(
      mintKeypair.publicKey, 0, authority, null, TOKEN_2022_PROGRAM_ID
    )
  );
  // Payer creates the account; mint keypair must sign so the new mint address is authorized.
  await sendAndConfirmTransaction(provider.connection, tx, [(admin as any).payer, mintKeypair]);
}

/**
 * Covers happy-path registration for resource ids 0–5 and negative coverage for
 * an out-of-range resource id (6), which the program must reject.
 */
describe("Resource Manager — Create Resource Mints", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.ResourceManager as Program<ResourceManager>;
  const admin = provider.wallet as anchor.Wallet;

  const resourceNames = ["Wood", "Iron", "Gold", "Leather", "Stone", "Diamond"];
  const resourceSymbols = ["WOOD", "IRON", "GOLD", "LEATHER", "STONE", "DIAMOND"];

  before(async () => {
    for (let i = 0; i < 6; i++) {
      const resourceMintInfoPda = PublicKey.findProgramAddressSync(
        [Buffer.from("resource_mint"), Buffer.from([i])],
        program.programId
      )[0];
      const existing = await provider.connection.getAccountInfo(resourceMintInfoPda);
      if (existing) {
        const mintInfo = await program.account.resourceMintInfo.fetch(resourceMintInfoPda);
        state.resourceMints.push({ publicKey: mintInfo.mint });
      } else {
        state.resourceMints.push(Keypair.generate());
      }
    }
  });

  it("creates all 6 resource mints with metadata", async () => {
    for (let i = 0; i < 6; i++) {
      const resourceMintInfoPda = PublicKey.findProgramAddressSync(
        [Buffer.from("resource_mint"), Buffer.from([i])],
        program.programId
      )[0];

      const existing = await provider.connection.getAccountInfo(resourceMintInfoPda);
      if (existing) {
        const mintInfo = await program.account.resourceMintInfo.fetch(resourceMintInfoPda);
        assert.equal(mintInfo.resourceId, i);
        assert.ok(mintInfo.mint.equals(state.resourceMints[i].publicKey));
        continue;
      }

      const mintKeypair = state.resourceMints[i] as Keypair;
      await createToken2022Mint(provider, mintKeypair, state.resourceAuthorityPda!);

      await program.methods
        .createResourceMint(i, resourceNames[i], resourceSymbols[i], `https://cossack.game/resources/${i}`)
        .accounts({
          mint: mintKeypair.publicKey,
          resourceMintInfo: resourceMintInfoPda,
          admin: admin.publicKey,
        })
        .rpc();

      const mintInfo = await program.account.resourceMintInfo.fetch(resourceMintInfoPda);
      assert.equal(mintInfo.resourceId, i);
      assert.ok(mintInfo.mint.equals(mintKeypair.publicKey));
    }
  });

  it("rejects invalid resource ID (6)", async () => {
    // Id 6 is outside the allowed 0..5 range; program should error without corrupting state.
    const badMint = Keypair.generate();
    await createToken2022Mint(provider, badMint, state.resourceAuthorityPda!);

    const pda = PublicKey.findProgramAddressSync(
      [Buffer.from("resource_mint"), Buffer.from([6])],
      program.programId
    )[0];

    try {
      // Must not succeed: invalid resource id should map to a defined program error.
      await program.methods
        .createResourceMint(6, "Invalid", "INV", "https://x")
        .accounts({
          mint: badMint.publicKey,
          resourceMintInfo: pda,
          admin: admin.publicKey,
        })
        .rpc();
      assert.fail("Expected error");
    } catch (err: any) {
      assert.include(err.toString(), "InvalidResourceId");
    }
  });
});
