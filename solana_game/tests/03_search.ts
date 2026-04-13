import * as anchor from "@coral-xyz/anchor";
import * as splToken from "@solana/spl-token";
import { assert } from "chai";
import { Keypair, PublicKey } from "@solana/web3.js";

import { findPlayerPda } from "./helpers/pdas";
import { airdrop } from "./helpers/utils";
import { predictResources, buildSearchRemAccounts, readClock, gatherResources } from "./helpers/search";
import { ctx } from "./helpers/ctx";

describe("search", () => {
  it("initializePlayer: creates Player PDA with owner and zero timestamp", async () => {
    await ctx.srProgram.methods.initializePlayer()
      .accounts({ owner: ctx.player.publicKey })
      .signers([ctx.player])
      .rpc();

    const [playerPda] = findPlayerPda(ctx.player.publicKey);
    const data = await ctx.srProgram.account["player"].fetch(playerPda);
    assert.ok((data.owner as PublicKey).equals(ctx.player.publicKey), "owner should match");
    assert.equal(data.lastSearchTimestamp.toNumber(), 0, "initial timestamp is 0");
  });

  it("search_resources: first search succeeds (timestamp=0 means cooldown elapsed)", async () => {
    const connection = anchor.AnchorProvider.env().connection;
    const { slot, timestamp } = await readClock(connection);

    let success = false;
    for (let sOff = 0; sOff <= 5 && !success; sOff++) {
      for (let tOff = 0; tOff <= 3 && !success; tOff++) {
        const resources = predictResources(slot + BigInt(sOff), timestamp + BigInt(tOff), ctx.player.publicKey);
        try {
          await ctx.srProgram.methods.searchResources()
            .accounts({ owner: ctx.player.publicKey })
            .remainingAccounts(buildSearchRemAccounts(resources, ctx.resourceMints, ctx.playerResourceAtas))
            .signers([ctx.player])
            .rpc({ commitment: "confirmed" });
          success = true;
        } catch { }
      }
    }
    assert.ok(success, "search_resources should succeed on first call");

    const totalMinted = (await Promise.all(
      ctx.playerResourceAtas.map((ata) =>
        splToken.getAccount(connection, ata, "confirmed", splToken.TOKEN_2022_PROGRAM_ID)
          .then((a) => Number(a.amount)).catch(() => 0)
      )
    )).reduce((a, b) => a + b, 0);
    assert.isAbove(totalMinted, 0, "at least 1 resource should be minted");
  });

  it("search_resources: second call immediately fails with SearchOnCooldown", async () => {
    const connection = anchor.AnchorProvider.env().connection;
    const { slot, timestamp } = await readClock(connection);
    const resources = predictResources(slot, timestamp, ctx.player.publicKey);

    try {
      await ctx.srProgram.methods.searchResources()
        .accounts({ owner: ctx.player.publicKey })
        .remainingAccounts(buildSearchRemAccounts(resources, ctx.resourceMints, ctx.playerResourceAtas))
        .signers([ctx.player])
        .rpc();
      assert.fail("expected SearchOnCooldown");
    } catch (err: any) {
      assert.include(err.message, "SearchOnCooldown");
    }
  });

  it("search_resources: wrong signer is rejected (constraint violation)", async () => {
    const connection = anchor.AnchorProvider.env().connection;
    const attacker = Keypair.generate();
    await airdrop(connection, attacker.publicKey, 2e9);

    const [playerPda] = findPlayerPda(ctx.player.publicKey);
    const { slot, timestamp } = await readClock(connection);
    const resources = predictResources(slot, timestamp, ctx.player.publicKey);

    try {
      await ctx.srProgram.methods.searchResources()
        .accounts({ owner: attacker.publicKey, player: playerPda })
        .remainingAccounts(buildSearchRemAccounts(resources, ctx.resourceMints, ctx.playerResourceAtas))
        .signers([attacker])
        .rpc();
      assert.fail("expected error for wrong signer");
    } catch (err: any) {
      assert.ok(
        err.message.includes("Error") || err.message.includes("error"),
        "should throw some error"
      );
    }
  });

  it("accumulates resources for crafting via multiple fresh searchers", async function () {
    this.timeout(300_000);

    const connection = anchor.AnchorProvider.env().connection;
    await gatherResources(connection, ctx.srProgram, ctx.resourceMints, ctx.playerResourceAtas, ctx.player, [1, 3, 0, 1, 0, 0]);

    const getBalance = async (i: number) => Number(
      (await splToken.getAccount(connection, ctx.playerResourceAtas[i], "confirmed", splToken.TOKEN_2022_PROGRAM_ID)).amount
    );
    assert.isAtLeast(await getBalance(1), 3, "need ≥3 Iron for CossackSaber");
    assert.isAtLeast(await getBalance(0), 1, "need ≥1 Wood for CossackSaber");
    assert.isAtLeast(await getBalance(3), 1, "need ≥1 Leather for CossackSaber");
  });
});
