/**
 * Tests initialization of the ResourceAuthority PDA on-chain account.
 * The authority account is the program-derived address that gates resource mint
 * configuration and is referenced by later tests in the suite.
 */
import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { PublicKey } from "@solana/web3.js";
import { assert } from "chai";
import { ResourceManager } from "../../../target/types/resource_manager";
import { state } from "../../shared_state";

/**
 * Verifies that `initializeAuthority` creates or updates the resource authority
 * PDA and that the on-chain `admin` field matches the signing wallet’s public key.
 */
describe("Resource Manager — Initialize Authority", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.ResourceManager as Program<ResourceManager>;
  const admin = provider.wallet as anchor.Wallet;

  before(() => {
    // Derive the canonical PDA seed so shared_state and assertions use the same address.
    [state.resourceAuthorityPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("resource_authority")],
      program.programId
    );
  });

  it("initializes the resource authority PDA", async () => {
    const existing = await provider.connection.getAccountInfo(state.resourceAuthorityPda!);
    if (!existing) {
      await program.methods
        .initializeAuthority()
        .accounts({ admin: admin.publicKey })
        .rpc();
    }

    const authority = await program.account.resourceAuthority.fetch(state.resourceAuthorityPda!);
    assert.ok(authority.admin.equals(admin.publicKey));
  });
});
