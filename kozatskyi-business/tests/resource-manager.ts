import * as anchor from "@coral-xyz/anchor";
import { BN, Program } from "@coral-xyz/anchor";
import { assert } from "chai";
import { PublicKey, SystemProgram } from "@solana/web3.js";

import { ResourceManager } from "../target/types/resource_manager";

describe("resource_manager", () => {
  anchor.setProvider(anchor.AnchorProvider.env());

  const provider = anchor.getProvider() as anchor.AnchorProvider;
  const program = anchor.workspace.resourceManager as Program<ResourceManager>;
  const itemPrices = [new BN(10), new BN(20), new BN(30), new BN(40)];

  const [gameConfig] = PublicKey.findProgramAddressSync(
    [Buffer.from("game_config")],
    program.programId
  );

  it("initializes the game config", async () => {
    await program.methods
      .initializeGame(itemPrices)
      .accountsStrict({
        admin: provider.wallet.publicKey,
        gameConfig,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const account = await program.account.gameConfig.fetch(gameConfig);

    assert.isTrue(account.admin.equals(provider.wallet.publicKey));
    assert.equal(
      account.bump,
      PublicKey.findProgramAddressSync(
        [Buffer.from("game_config")],
        program.programId
      )[1]
    );
    assert.deepEqual(
      account.itemPrices.map((value) => value.toNumber()),
      itemPrices.map((value) => value.toNumber())
    );
    assert.isTrue(account.magicTokenMint.equals(PublicKey.default));
    assert.equal(account.resourceMints.length, 6);
    assert.isTrue(
      account.resourceMints.every((mint) => mint.equals(PublicKey.default))
    );
  });
});
