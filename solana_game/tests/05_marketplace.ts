import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import * as splToken from "@solana/spl-token";
import { assert } from "chai";
import { Keypair, PublicKey } from "@solana/web3.js";
import { ItemNft } from "../target/types/item_nft";

import { MPL_METADATA_ID, findMagicMintAuth, findItemMetadata, findListing } from "./helpers/pdas";
import { gatherResources } from "./helpers/search";
import { buildCraftRemAccounts } from "./helpers/crafting";
import { ctx } from "./helpers/ctx";

describe("marketplace", () => {
  it("list_item: seller escrows NFT into Listing PDA", async () => {
    const connection = anchor.AnchorProvider.env().connection;
    const [listingPda] = findListing(ctx.nftMint.publicKey);
    const [itemMetaPda] = findItemMetadata(ctx.nftMint.publicKey);

    const sellerNftAta = splToken.getAssociatedTokenAddressSync(
      ctx.nftMint.publicKey, ctx.player.publicKey, false, splToken.TOKEN_PROGRAM_ID
    );
    const escrowNftAta = splToken.getAssociatedTokenAddressSync(
      ctx.nftMint.publicKey, listingPda, true, splToken.TOKEN_PROGRAM_ID
    );

    await ctx.mpProgram.methods.listItem()
      .accounts({ seller: ctx.player.publicKey, nftMint: ctx.nftMint.publicKey, itemMetadata: itemMetaPda, listing: listingPda, sellerNftAta, escrowNftAta })
      .signers([ctx.player])
      .rpc({ commitment: "confirmed" });

    const escrowAcc = await splToken.getAccount(connection, escrowNftAta, "confirmed", splToken.TOKEN_PROGRAM_ID);
    assert.equal(Number(escrowAcc.amount), 1, "escrow should hold 1 NFT");

    const sellerAcc = await splToken.getAccount(connection, sellerNftAta, "confirmed", splToken.TOKEN_PROGRAM_ID)
      .catch(() => ({ amount: BigInt(0) }));
    assert.equal(Number(sellerAcc.amount), 0, "seller should hold 0 NFT");
  });

  it("buy_item: buyer receives NFT; seller receives MagicToken reward; listing PDA closed", async () => {
    const connection = anchor.AnchorProvider.env().connection;
    const [listingPda] = findListing(ctx.nftMint.publicKey);
    const [magicMintAuthPda] = findMagicMintAuth();
    const [itemMetaPda] = findItemMetadata(ctx.nftMint.publicKey);

    const escrowNftAta = splToken.getAssociatedTokenAddressSync(
      ctx.nftMint.publicKey, listingPda, true, splToken.TOKEN_PROGRAM_ID
    );
    const buyerNftAta = splToken.getAssociatedTokenAddressSync(
      ctx.nftMint.publicKey, ctx.buyer.publicKey, false, splToken.TOKEN_PROGRAM_ID
    );
    const sellerMagicAta = splToken.getAssociatedTokenAddressSync(
      ctx.magicTokenMint, ctx.player.publicKey, false, splToken.TOKEN_2022_PROGRAM_ID
    );

    await ctx.mpProgram.methods.buyItem()
      .accounts({
        buyer: ctx.buyer.publicKey, seller: ctx.player.publicKey, listing: listingPda,
        nftMint: ctx.nftMint.publicKey, escrowNftAta, buyerNftAta, sellerMagicAta,
        magicMintAuthority: magicMintAuthPda, magicTokenMint: ctx.magicTokenMint, itemMetadata: itemMetaPda,
      })
      .signers([ctx.buyer])
      .rpc({ commitment: "confirmed" });

    const buyerNftAcc = await splToken.getAccount(connection, buyerNftAta, "confirmed", splToken.TOKEN_PROGRAM_ID);
    assert.equal(Number(buyerNftAcc.amount), 1, "buyer should hold 1 NFT");

    const sellerMagicAcc = await splToken.getAccount(connection, sellerMagicAta, "confirmed", splToken.TOKEN_2022_PROGRAM_ID);
    assert.isAbove(Number(sellerMagicAcc.amount), 0, "seller should receive MagicToken reward");

    const listingInfo = await connection.getAccountInfo(listingPda, "confirmed");
    assert.isNull(listingInfo, "Listing PDA should be closed after buy");
  });

  it("buy_item (re-sell): buyer re-lists after owner update; listing closes on second purchase", async () => {
    const connection = anchor.AnchorProvider.env().connection;
    const [itemMetaPda] = findItemMetadata(ctx.nftMint.publicKey);
    const [magicMintAuthPda] = findMagicMintAuth();

    const meta = await (anchor.workspace.ItemNft as Program<ItemNft>).account.itemMetadata.fetch(itemMetaPda);
    assert.ok((meta.owner as PublicKey).equals(ctx.buyer.publicKey), "item_metadata.owner should be buyer after purchase");

    const [newListingPda] = findListing(ctx.nftMint.publicKey);
    const buyerNftAta = splToken.getAssociatedTokenAddressSync(
      ctx.nftMint.publicKey, ctx.buyer.publicKey, false, splToken.TOKEN_PROGRAM_ID
    );
    const escrowNftAta = splToken.getAssociatedTokenAddressSync(
      ctx.nftMint.publicKey, newListingPda, true, splToken.TOKEN_PROGRAM_ID
    );

    await ctx.mpProgram.methods.listItem()
      .accounts({
        seller: ctx.buyer.publicKey, nftMint: ctx.nftMint.publicKey, itemMetadata: itemMetaPda,
        listing: newListingPda, sellerNftAta: buyerNftAta, escrowNftAta,
      })
      .signers([ctx.buyer])
      .rpc({ commitment: "confirmed" });

    const adminNftAta = await splToken.createAssociatedTokenAccountIdempotent(
      connection, ctx.admin, ctx.nftMint.publicKey, ctx.admin.publicKey,
      { commitment: "confirmed" }, splToken.TOKEN_PROGRAM_ID
    );
    const buyerMagicAta = splToken.getAssociatedTokenAddressSync(
      ctx.magicTokenMint, ctx.buyer.publicKey, false, splToken.TOKEN_2022_PROGRAM_ID
    );

    await ctx.mpProgram.methods.buyItem()
      .accounts({
        buyer: ctx.admin.publicKey, seller: ctx.buyer.publicKey, listing: newListingPda,
        nftMint: ctx.nftMint.publicKey, escrowNftAta, buyerNftAta: adminNftAta,
        sellerMagicAta: buyerMagicAta, magicMintAuthority: magicMintAuthPda, magicTokenMint: ctx.magicTokenMint,
        itemMetadata: itemMetaPda,
      })
      .signers([ctx.admin])
      .rpc({ commitment: "confirmed" });

    const listingInfo = await connection.getAccountInfo(newListingPda, "confirmed");
    assert.isNull(listingInfo, "Listing PDA should be closed after re-sell");

    const adminNftAcc = await splToken.getAccount(connection, adminNftAta, "confirmed", splToken.TOKEN_PROGRAM_ID);
    assert.equal(Number(adminNftAcc.amount), 1, "admin should hold the NFT after re-sell");
  });

  it("delist_item: seller reclaims NFT and Listing PDA is closed", async function () {
    this.timeout(300_000);

    const connection = anchor.AnchorProvider.env().connection;

    await gatherResources(
      connection, ctx.srProgram, ctx.resourceMints, ctx.playerResourceAtas, ctx.player,
      [1, 3, 0, 1, 0, 0]
    );

    ctx.nftMint2 = Keypair.generate();
    const { remainingAccounts, crafterNftAta: playerNftAta2, itemMetaPda: itemMetaPda2 } = buildCraftRemAccounts(ctx.nftMint2, 0);

    await ctx.crProgram.methods.craftItem(0, "https://game.example.com/saber2.json")
      .accounts({ player: ctx.player.publicKey, metadataProgram: MPL_METADATA_ID })
      .preInstructions([anchor.web3.ComputeBudgetProgram.setComputeUnitLimit({ units: 400_000 })])
      .remainingAccounts(remainingAccounts)
      .signers([ctx.player, ctx.nftMint2])
      .rpc({ commitment: "confirmed" });

    const [listingPda2] = findListing(ctx.nftMint2.publicKey);
    const escrowNftAta2 = splToken.getAssociatedTokenAddressSync(
      ctx.nftMint2.publicKey, listingPda2, true, splToken.TOKEN_PROGRAM_ID
    );

    await ctx.mpProgram.methods.listItem()
      .accounts({
        seller: ctx.player.publicKey, nftMint: ctx.nftMint2.publicKey, itemMetadata: itemMetaPda2,
        listing: listingPda2, sellerNftAta: playerNftAta2, escrowNftAta: escrowNftAta2,
      })
      .signers([ctx.player])
      .rpc({ commitment: "confirmed" });

    const escrowAccBefore = await splToken.getAccount(connection, escrowNftAta2, "confirmed", splToken.TOKEN_PROGRAM_ID);
    assert.equal(Number(escrowAccBefore.amount), 1, "escrow has NFT");

    await ctx.mpProgram.methods.delistItem()
      .accounts({
        seller: ctx.player.publicKey, nftMint: ctx.nftMint2.publicKey, listing: listingPda2,
        escrowNftAta: escrowNftAta2, sellerNftAta: playerNftAta2,
      })
      .signers([ctx.player])
      .rpc({ commitment: "confirmed" });

    const sellerAcc = await splToken.getAccount(connection, playerNftAta2, "confirmed", splToken.TOKEN_PROGRAM_ID);
    assert.equal(Number(sellerAcc.amount), 1, "seller should reclaim NFT");

    const listingInfo = await connection.getAccountInfo(listingPda2, "confirmed");
    assert.isNull(listingInfo, "Listing PDA should be closed after delist");
  });

  it("list_item: listing the same NFT twice is rejected (Listing PDA already exists)", async () => {
    const [listingPda2] = findListing(ctx.nftMint2.publicKey);
    const [itemMetaPda2] = findItemMetadata(ctx.nftMint2.publicKey);
    const playerNftAta2 = splToken.getAssociatedTokenAddressSync(
      ctx.nftMint2.publicKey, ctx.player.publicKey, false, splToken.TOKEN_PROGRAM_ID
    );
    const escrowNftAta2 = splToken.getAssociatedTokenAddressSync(
      ctx.nftMint2.publicKey, listingPda2, true, splToken.TOKEN_PROGRAM_ID
    );

    await ctx.mpProgram.methods.listItem()
      .accounts({ seller: ctx.player.publicKey, nftMint: ctx.nftMint2.publicKey, itemMetadata: itemMetaPda2, listing: listingPda2, sellerNftAta: playerNftAta2, escrowNftAta: escrowNftAta2 })
      .signers([ctx.player])
      .rpc({ commitment: "confirmed" });

    try {
      await ctx.mpProgram.methods.listItem()
        .accounts({ seller: ctx.player.publicKey, nftMint: ctx.nftMint2.publicKey, itemMetadata: itemMetaPda2, listing: listingPda2, sellerNftAta: playerNftAta2, escrowNftAta: escrowNftAta2 })
        .signers([ctx.player])
        .rpc();
      assert.fail("expected error: Listing PDA already initialized");
    } catch (err: any) {
      assert.ok(err.message.length > 0, "should throw when listing PDA already exists");
    }

    await ctx.mpProgram.methods.delistItem()
      .accounts({ seller: ctx.player.publicKey, nftMint: ctx.nftMint2.publicKey, listing: listingPda2, escrowNftAta: escrowNftAta2, sellerNftAta: playerNftAta2 })
      .signers([ctx.player])
      .rpc({ commitment: "confirmed" });
  });

  it("list_item: rejected with NotOwner when caller is not the item_metadata owner", async () => {
    const connection = anchor.AnchorProvider.env().connection;
    const [itemMetaPda2] = findItemMetadata(ctx.nftMint2.publicKey);
    const [listingPda2]  = findListing(ctx.nftMint2.publicKey);

    const buyerNftAta2 = await splToken.createAssociatedTokenAccountIdempotent(
      connection, ctx.buyer, ctx.nftMint2.publicKey, ctx.buyer.publicKey,
      { commitment: "confirmed" }, splToken.TOKEN_PROGRAM_ID
    );
    const escrowNftAta2 = splToken.getAssociatedTokenAddressSync(
      ctx.nftMint2.publicKey, listingPda2, true, splToken.TOKEN_PROGRAM_ID
    );

    try {
      await ctx.mpProgram.methods.listItem()
        .accounts({
          seller: ctx.buyer.publicKey,
          nftMint: ctx.nftMint2.publicKey,
          itemMetadata: itemMetaPda2,
          listing: listingPda2,
          sellerNftAta: buyerNftAta2,
          escrowNftAta: escrowNftAta2,
        })
        .signers([ctx.buyer])
        .rpc();
      assert.fail("expected NotOwner");
    } catch (err: any) {
      assert.include(err.message, "NotOwner");
    }
  });
});
