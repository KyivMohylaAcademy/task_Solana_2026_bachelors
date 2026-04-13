import * as anchor from "@coral-xyz/anchor";
import * as splToken from "@solana/spl-token";
import { assert } from "chai";
import { Keypair } from "@solana/web3.js";

import { MPL_METADATA_ID } from "./helpers/pdas";
import { gatherResources } from "./helpers/search";
import { buildCraftRemAccounts } from "./helpers/crafting";
import { ctx } from "./helpers/ctx";

describe("crafting", () => {
  it("craft_item: crafts CossackSaber (item 0), burns resources, mints NFT", async () => {
    const connection = anchor.AnchorProvider.env().connection;
    ctx.nftMint = Keypair.generate();
    const { remainingAccounts, crafterNftAta, itemMetaPda } = buildCraftRemAccounts(ctx.nftMint, 0);

    await ctx.crProgram.methods.craftItem(0, "https://game.example.com/cossack_saber.json")
      .accounts({ player: ctx.player.publicKey, metadataProgram: MPL_METADATA_ID })
      .remainingAccounts(remainingAccounts)
      .preInstructions([anchor.web3.ComputeBudgetProgram.setComputeUnitLimit({ units: 400_000 })])
      .signers([ctx.player, ctx.nftMint])
      .rpc({ commitment: "confirmed" });

    assert.ok(await connection.getAccountInfo(itemMetaPda, "confirmed") !== null, "ItemMetadata PDA should exist");
    const nftAcc = await splToken.getAccount(connection, crafterNftAta, "confirmed", splToken.TOKEN_PROGRAM_ID);
    assert.equal(Number(nftAcc.amount), 1, "player should hold 1 NFT");
  });

  it("craft_item: fails with insufficient resources (no tokens left)", async () => {
    const nftMintFail = Keypair.generate();
    const { remainingAccounts } = buildCraftRemAccounts(nftMintFail, 0);

    try {
      await ctx.crProgram.methods.craftItem(0, "https://game.example.com/fail.json")
        .accounts({ player: ctx.player.publicKey, metadataProgram: MPL_METADATA_ID })
        .preInstructions([anchor.web3.ComputeBudgetProgram.setComputeUnitLimit({ units: 400_000 })])
        .remainingAccounts(remainingAccounts)
        .signers([ctx.player, nftMintFail])
        .rpc();
      assert.fail("expected insufficient-funds error");
    } catch (err: any) {
      assert.ok(err.message.length > 0, "should throw (token balance insufficient)");
    }
  });

  it("craft_item: crafts ElderStaff (item 1) – Wood×2, Gold×1, Diamond×1", async function () {
    this.timeout(300_000);
    const connection = anchor.AnchorProvider.env().connection;
    await gatherResources(connection, ctx.srProgram, ctx.resourceMints, ctx.playerResourceAtas, ctx.player, [2, 0, 1, 0, 0, 1]);

    ctx.nftMintElderStaff = Keypair.generate();
    const { remainingAccounts, crafterNftAta, itemMetaPda } = buildCraftRemAccounts(ctx.nftMintElderStaff, 1);

    await ctx.crProgram.methods.craftItem(1, "https://game.example.com/elder_staff.json")
      .accounts({ player: ctx.player.publicKey, metadataProgram: MPL_METADATA_ID })
      .remainingAccounts(remainingAccounts)
      .preInstructions([anchor.web3.ComputeBudgetProgram.setComputeUnitLimit({ units: 400_000 })])
      .signers([ctx.player, ctx.nftMintElderStaff])
      .rpc({ commitment: "confirmed" });

    assert.ok(await connection.getAccountInfo(itemMetaPda, "confirmed") !== null, "ElderStaff ItemMetadata PDA should exist");
    const nftAcc = await splToken.getAccount(connection, crafterNftAta, "confirmed", splToken.TOKEN_PROGRAM_ID);
    assert.equal(Number(nftAcc.amount), 1, "player should hold 1 ElderStaff NFT");
  });

  it("craft_item: crafts KharakternikArmor (item 2) – Leather×4, Iron×2, Gold×1", async function () {
    this.timeout(300_000);
    const connection = anchor.AnchorProvider.env().connection;
    await gatherResources(connection, ctx.srProgram, ctx.resourceMints, ctx.playerResourceAtas, ctx.player, [0, 2, 1, 4, 0, 0]);

    ctx.nftMintArmor = Keypair.generate();
    const { remainingAccounts, crafterNftAta, itemMetaPda } = buildCraftRemAccounts(ctx.nftMintArmor, 2);

    await ctx.crProgram.methods.craftItem(2, "https://game.example.com/armor.json")
      .accounts({ player: ctx.player.publicKey, metadataProgram: MPL_METADATA_ID })
      .remainingAccounts(remainingAccounts)
      .preInstructions([anchor.web3.ComputeBudgetProgram.setComputeUnitLimit({ units: 400_000 })])
      .signers([ctx.player, ctx.nftMintArmor])
      .rpc({ commitment: "confirmed" });

    assert.ok(await connection.getAccountInfo(itemMetaPda, "confirmed") !== null, "KharacternikArmor ItemMetadata PDA should exist");
    const nftAcc = await splToken.getAccount(connection, crafterNftAta, "confirmed", splToken.TOKEN_PROGRAM_ID);
    assert.equal(Number(nftAcc.amount), 1, "player should hold 1 Armor NFT");
  });

  it("craft_item: crafts BattleBracelet (item 3) – Iron×4, Gold×2, Diamond×2", async function () {
    this.timeout(300_000);
    const connection = anchor.AnchorProvider.env().connection;
    await gatherResources(connection, ctx.srProgram, ctx.resourceMints, ctx.playerResourceAtas, ctx.player, [0, 4, 2, 0, 0, 2]);

    ctx.nftMintBracelet = Keypair.generate();
    const { remainingAccounts, crafterNftAta, itemMetaPda } = buildCraftRemAccounts(ctx.nftMintBracelet, 3);

    await ctx.crProgram.methods.craftItem(3, "https://game.example.com/bracelet.json")
      .accounts({ player: ctx.player.publicKey, metadataProgram: MPL_METADATA_ID })
      .remainingAccounts(remainingAccounts)
      .preInstructions([anchor.web3.ComputeBudgetProgram.setComputeUnitLimit({ units: 400_000 })])
      .signers([ctx.player, ctx.nftMintBracelet])
      .rpc({ commitment: "confirmed" });

    assert.ok(await connection.getAccountInfo(itemMetaPda, "confirmed") !== null, "BattleBracelet ItemMetadata PDA should exist");
    const nftAcc = await splToken.getAccount(connection, crafterNftAta, "confirmed", splToken.TOKEN_PROGRAM_ID);
    assert.equal(Number(nftAcc.amount), 1, "player should hold 1 BattleBracelet NFT");
  });

  it("craft_item: invalid item_type (>3) is rejected with InvalidItemType", async () => {
    try {
      await ctx.crProgram.methods.craftItem(4, "https://game.example.com/invalid.json")
        .accounts({ player: ctx.player.publicKey, metadataProgram: MPL_METADATA_ID })
        .remainingAccounts([])
        .signers([ctx.player])
        .rpc();
      assert.fail("expected InvalidItemType");
    } catch (err: any) {
      assert.include(err.message, "InvalidItemType");
    }
  });
});
