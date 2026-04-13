import * as anchor from "@coral-xyz/anchor";
import * as splToken from "@solana/spl-token";
import { assert } from "chai";
import { Keypair, PublicKey } from "@solana/web3.js";

import { findResourceMintAuth } from "./helpers/pdas";
import { airdrop } from "./helpers/utils";
import { ctx } from "./helpers/ctx";

describe("resource_manager", () => {
  it("initializeGame: GameConfig has correct admin and default prices", async () => {
    const cfg = await ctx.rmProgram.account["gameConfig"].fetch(ctx.gameConfigPda);
    assert.ok((cfg.admin as PublicKey).equals(ctx.admin.publicKey), "admin should match");
    const prices = (cfg.itemPrices as anchor.BN[]).map((p: anchor.BN) => p.toNumber());
    assert.deepEqual(prices, [10, 15, 20, 25], "default item prices");
  });

  it("registerPrograms: GameConfig has correct program IDs", async () => {
    const { SEARCH_ID, CRAFTING_ID, MARKETPLACE_ID } = await import("./helpers/pdas");
    const cfg = await ctx.rmProgram.account["gameConfig"].fetch(ctx.gameConfigPda);
    assert.ok((cfg.searchProgram     as PublicKey).equals(SEARCH_ID),       "search program");
    assert.ok((cfg.craftingProgram   as PublicKey).equals(CRAFTING_ID),     "crafting program");
    assert.ok((cfg.marketplaceProgram as PublicKey).equals(MARKETPLACE_ID), "marketplace program");
  });

  it("registerResourceMint: all 6 mints recorded in GameConfig", async () => {
    const cfg = await ctx.rmProgram.account["gameConfig"].fetch(ctx.gameConfigPda);
    const mints = cfg.resourceMints as PublicKey[];
    for (let i = 0; i < 6; i++) {
      assert.ok(mints[i].equals(ctx.resourceMints[i]), `resource mint ${i} should match`);
    }
  });

  it("registerMagicTokenMint: magic token mint recorded", async () => {
    const cfg = await ctx.rmProgram.account["gameConfig"].fetch(ctx.gameConfigPda);
    assert.ok((cfg.magicTokenMint as PublicKey).equals(ctx.magicTokenMint), "magic token mint should match");
  });

  it("updateItemPrices: admin can update prices", async () => {
    const newPrices = [100, 200, 300, 400];
    await ctx.rmProgram.methods.updateItemPrices(newPrices.map((p) => new anchor.BN(p)))
      .accounts({ admin: ctx.admin.publicKey, gameConfig: ctx.gameConfigPda })
      .signers([ctx.admin])
      .rpc();

    const cfg = await ctx.rmProgram.account["gameConfig"].fetch(ctx.gameConfigPda);
    assert.deepEqual((cfg.itemPrices as anchor.BN[]).map((p: anchor.BN) => p.toNumber()), newPrices);

    await ctx.rmProgram.methods.updateItemPrices([10, 15, 20, 25].map((p) => new anchor.BN(p)))
      .accounts({ admin: ctx.admin.publicKey, gameConfig: ctx.gameConfigPda })
      .signers([ctx.admin])
      .rpc();
  });

  it("updateItemPrices: non-admin is rejected with NotAdmin", async () => {
    try {
      await ctx.rmProgram.methods.updateItemPrices([99, 99, 99, 99].map((p) => new anchor.BN(p)))
        .accounts({ admin: ctx.player.publicKey, gameConfig: ctx.gameConfigPda })
        .signers([ctx.player])
        .rpc();
      assert.fail("expected NotAdmin error");
    } catch (err: any) {
      assert.include(err.message, "NotAdmin");
    }
  });

  it("registerPrograms: non-admin is rejected with NotAdmin", async () => {
    try {
      await ctx.rmProgram.methods.registerPrograms(PublicKey.default, PublicKey.default, PublicKey.default)
        .accounts({ admin: ctx.player.publicKey, gameConfig: ctx.gameConfigPda })
        .signers([ctx.player])
        .rpc();
      assert.fail("expected NotAdmin error");
    } catch (err: any) {
      assert.include(err.message, "NotAdmin");
    }
  });

  it("mint_resource: direct call (not via CPI) is rejected with UnauthorizedCaller", async () => {
    const connection = anchor.AnchorProvider.env().connection;
    const fakeAuth = Keypair.generate();
    await airdrop(connection, fakeAuth.publicKey, 1e9);
    const [mintAuth] = findResourceMintAuth(0);

    try {
      await ctx.rmProgram.methods.mintResource(0, new anchor.BN(1))
        .accounts({
          callerAuthority: fakeAuth.publicKey,
          gameConfig: ctx.gameConfigPda,
          mintAuthority: mintAuth,
          mint: ctx.resourceMints[0],
          recipientAta: ctx.playerResourceAtas[0],
          tokenProgram: splToken.TOKEN_2022_PROGRAM_ID,
        })
        .signers([fakeAuth])
        .rpc();
      assert.fail("expected UnauthorizedCaller");
    } catch (err: any) {
      assert.include(err.message, "UnauthorizedCaller");
    }
  });

  it("burn_resource: direct call (not via CPI) is rejected with UnauthorizedCaller", async () => {
    const connection = anchor.AnchorProvider.env().connection;
    const fakeAuth = Keypair.generate();
    await airdrop(connection, fakeAuth.publicKey, 1e9);

    try {
      await ctx.rmProgram.methods.burnResource(0, new anchor.BN(1))
        .accounts({
          callerAuthority: fakeAuth.publicKey,
          player: ctx.player.publicKey,
          gameConfig: ctx.gameConfigPda,
          mint: ctx.resourceMints[0],
          fromAta: ctx.playerResourceAtas[0],
          tokenProgram: splToken.TOKEN_2022_PROGRAM_ID,
        })
        .signers([fakeAuth, ctx.player])
        .rpc();
      assert.fail("expected UnauthorizedCaller");
    } catch (err: any) {
      assert.include(err.message, "UnauthorizedCaller");
    }
  });

  it("registerResourceMint: invalid type (>5) is rejected with InvalidResourceType", async () => {
    try {
      await ctx.rmProgram.methods.registerResourceMint(6)
        .accounts({ admin: ctx.admin.publicKey, gameConfig: ctx.gameConfigPda, mint: ctx.resourceMints[0] })
        .signers([ctx.admin])
        .rpc();
      assert.fail("expected InvalidResourceType");
    } catch (err: any) {
      assert.include(err.message, "InvalidResourceType");
    }
  });
});
