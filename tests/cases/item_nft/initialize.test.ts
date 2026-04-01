import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { PublicKey } from "@solana/web3.js";
import { assert } from "chai";
import { ItemNft } from "../../../target/types/item_nft";
import { state } from "../../shared_state";

/**
 * Tests ItemNftAuthority PDA initialization for the item NFT program.
 */
describe("Item NFT — Initialize", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.ItemNft as Program<ItemNft>;
  const admin = provider.wallet as anchor.Wallet;

  /** Derives the item_nft authority PDA and stores it on shared {@link state}. */
  before(() => {
    [state.itemAuthorityPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("item_nft_authority")],
      program.programId
    );
  });

  it("initializes the item NFT authority", async () => {
    const existing = await provider.connection.getAccountInfo(state.itemAuthorityPda!);
    if (!existing) {
      await program.methods
        .initializeAuthority()
        .accounts({ admin: admin.publicKey })
        .rpc();
    }

    const authority = await program.account.itemNftAuthority.fetch(state.itemAuthorityPda!);
    assert.ok(authority.admin.equals(admin.publicKey));
  });
});
