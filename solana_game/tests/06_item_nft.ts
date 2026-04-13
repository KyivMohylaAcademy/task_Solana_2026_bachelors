import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { assert } from "chai";
import { Keypair } from "@solana/web3.js";
import { ItemNft } from "../target/types/item_nft";

import { findItemMetadata } from "./helpers/pdas";
import { airdrop } from "./helpers/utils";
import { ctx } from "./helpers/ctx";

describe("item_nft", () => {
  it("update_item_owner: direct call (not via marketplace CPI) is rejected with UnauthorizedCaller", async () => {
    const connection = anchor.AnchorProvider.env().connection;
    const inProgram = anchor.workspace.ItemNft as Program<ItemNft>;
    const fakeAuth = Keypair.generate();
    await airdrop(connection, fakeAuth.publicKey, 1e9);

    const [itemMetaPda] = findItemMetadata(ctx.nftMintElderStaff.publicKey);

    try {
      await inProgram.methods.updateItemOwner(fakeAuth.publicKey)
        .accounts({
          callerAuthority: fakeAuth.publicKey,
          gameConfig: ctx.gameConfigPda,
          mint: ctx.nftMintElderStaff.publicKey,
          itemMetadata: itemMetaPda,
        })
        .signers([fakeAuth])
        .rpc();
      assert.fail("expected UnauthorizedCaller");
    } catch (err: any) {
      assert.include(err.message, "UnauthorizedCaller");
    }
  });
});
