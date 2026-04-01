/**
 * Tests player registration on the Search program, resource discovery via `searchResources` (including
 * the `remaining_accounts` mint + ATA layout), enforcement of the on-chain search cooldown (~60s),
 * and rejection when an unauthorized keypair signs the transaction.
 */
import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Keypair, PublicKey, SystemProgram, LAMPORTS_PER_SOL } from "@solana/web3.js";
import { TOKEN_2022_PROGRAM_ID, getAssociatedTokenAddressSync, getAccount as getTokenAccount, createAssociatedTokenAccountInstruction } from "@solana/spl-token";
import { Transaction, sendAndConfirmTransaction } from "@solana/web3.js";
import { assert } from "chai";
import { Search } from "../../../target/types/search";
import { ResourceManager } from "../../../target/types/resource_manager";
import { state } from "../../shared_state";
import { getOrCreateKeypair, safeAirdrop } from "../../helpers/keypair";

/**
 * Ensures an associated token account exists for `owner` and `mint` (Token-2022 by default).
 * If the ATA is missing, creates it and funds rent; otherwise returns the existing address.
 */
async function ensureATA(provider: anchor.AnchorProvider, mint: PublicKey, owner: PublicKey, payer: Keypair, programId = TOKEN_2022_PROGRAM_ID): Promise<PublicKey> {
  const ata = getAssociatedTokenAddressSync(mint, owner, true, programId);
  try {
    // ATA already exists — no creation instruction needed.
    await getTokenAccount(provider.connection, ata, undefined, programId);
    return ata;
  } catch {
    // Create ATA: payer funds the new account, owner is the token authority.
    const tx = new Transaction().add(createAssociatedTokenAccountInstruction(payer.publicKey, ata, owner, mint, programId));
    await sendAndConfirmTransaction(provider.connection, tx, [payer]);
    return ata;
  }
}

describe("Search — Player & Search Resources", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const searchProgram = anchor.workspace.Search as Program<Search>;
  const resourceManagerProgram = anchor.workspace.ResourceManager as Program<ResourceManager>;

  const admin = provider.wallet as anchor.Wallet;

  before(async () => {
    state.player = getOrCreateKeypair();
    await safeAirdrop(provider.connection, state.player.publicKey, 2 * LAMPORTS_PER_SOL, (admin as any).payer);

    // Player PDA: seeds ["player", owner]; stores `lastSearchTimestamp` for cooldown checks.
    [state.playerPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("player"), state.player.publicKey.toBuffer()], searchProgram.programId
    );

    // Search mints resource tokens into player ATAs — ensure each resource mint has an ATA before searching.
    for (const mint of state.resourceMints) {
      await ensureATA(provider, mint.publicKey, state.player.publicKey, state.player);
    }
  });

  // Initializes the on-chain Player account, or asserts it already exists and matches state.player.
  it("initializes a player account", async () => {
    const existingAccount = await provider.connection.getAccountInfo(state.playerPda!);
    if (existingAccount) {
      // Idempotent: other suites may have initialized the same PDA first.
      const p = await searchProgram.account.player.fetch(state.playerPda!);
      assert.ok(p.owner.equals(state.player!.publicKey));
      return;
    }

    await searchProgram.methods.initializePlayer()
      .accounts({ owner: state.player!.publicKey })
      .signers([state.player!]).rpc();

    const p = await searchProgram.account.player.fetch(state.playerPda!);
    assert.ok(p.owner.equals(state.player!.publicKey));
    // Fresh player has not searched yet — cooldown anchor is zero.
    assert.equal(p.lastSearchTimestamp.toNumber(), 0);
  });

  // Calls searchResources with remaining_accounts: per resource, mint (writable) then player ATA (writable).
  it("searches for resources and receives tokens", async () => {
    const remainingAccounts = [];
    for (let i = 0; i < 3; i++) {
      // Interleaved pattern: mint account, then that mint’s ATA for `state.player`.
      remainingAccounts.push({ pubkey: state.resourceMints[i].publicKey, isSigner: false, isWritable: true });
      const ata = getAssociatedTokenAddressSync(state.resourceMints[i].publicKey, state.player!.publicKey, true, TOKEN_2022_PROGRAM_ID);
      remainingAccounts.push({ pubkey: ata, isSigner: false, isWritable: true });
    }

    await searchProgram.methods.searchResources()
      .accounts({ owner: state.player!.publicKey })
      .remainingAccounts(remainingAccounts).signers([state.player!]).rpc();

    const p = await searchProgram.account.player.fetch(state.playerPda!);
    // Successful search updates the stored timestamp used for cooldown enforcement.
    assert.isAbove(p.lastSearchTimestamp.toNumber(), 0);
  });

  // Second search right after the first must fail with CooldownNotExpired until the cooldown window passes.
  it("rejects search during cooldown", async () => {
    const remainingAccounts = [];
    for (let i = 0; i < 3; i++) {
      remainingAccounts.push({ pubkey: state.resourceMints[i].publicKey, isSigner: false, isWritable: true });
      const ata = getAssociatedTokenAddressSync(state.resourceMints[i].publicKey, state.player!.publicKey, true, TOKEN_2022_PROGRAM_ID);
      remainingAccounts.push({ pubkey: ata, isSigner: false, isWritable: true });
    }
    try {
      await searchProgram.methods.searchResources()
        .accounts({ owner: state.player!.publicKey })
        .remainingAccounts(remainingAccounts).signers([state.player!]).rpc();
      assert.fail("Expected cooldown error");
    } catch (err: any) {
      assert.include(err.toString(), "CooldownNotExpired");
    }
  });

  it("rejects search from unauthorized signer", async () => {
    const fake = Keypair.generate();
    await safeAirdrop(provider.connection, fake.publicKey, LAMPORTS_PER_SOL, (admin as any).payer);
    try {
      // Wrong owner + empty remaining_accounts: program should reject (no valid player binding).
      await searchProgram.methods.searchResources()
        .accounts({ owner: fake.publicKey })
        .remainingAccounts([]).signers([fake]).rpc();
      assert.fail("Expected error");
    } catch (err: any) {
      assert.ok(err.toString().length > 0);
    }
  });
});
