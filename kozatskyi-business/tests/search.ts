import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { assert } from "chai";
import { PublicKey, SystemProgram } from "@solana/web3.js";

import { Search } from "../target/types/search";

describe("search", () => {
  anchor.setProvider(anchor.AnchorProvider.env());

  const provider = anchor.getProvider() as anchor.AnchorProvider;
  const program = anchor.workspace.search as Program<Search>;

  const [playerPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("player"), provider.wallet.publicKey.toBuffer()],
    program.programId
  );

  it("initializes a player cooldown account", async () => {
    await program.methods
      .initializePlayer()
      .accountsStrict({
        owner: provider.wallet.publicKey,
        player: playerPda,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const player = await program.account.player.fetch(playerPda);

    assert.isTrue(player.owner.equals(provider.wallet.publicKey));
    assert.equal(player.lastSearchTimestamp.toNumber(), 0);
  });

  it("updates cooldown on search and rejects an immediate second search", async () => {
    await program.methods
      .searchResources()
      .accountsStrict({
        owner: provider.wallet.publicKey,
        player: playerPda,
      })
      .rpc();

    const player = await program.account.player.fetch(playerPda);
    assert.isAbove(player.lastSearchTimestamp.toNumber(), 0);

    try {
      await program.methods
        .searchResources()
        .accountsStrict({
          owner: provider.wallet.publicKey,
          player: playerPda,
        })
        .rpc();

      assert.fail("expected cooldown error");
    } catch (error) {
      assert.include(
        `${error}`,
        "Search cooldown is still active",
        "unexpected error when searching during cooldown"
      );
    }
  });
});
