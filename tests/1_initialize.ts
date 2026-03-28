import * as anchor from "@coral-xyz/anchor";
import { assert } from "chai";
import { TOKEN_2022_PROGRAM_ID, getMint } from "@solana/spl-token";
import { PublicKey, SystemProgram } from "@solana/web3.js";

import {
  ITEM_PRICES,
  RESOURCE_NAMES,
  adminKeypair,
  bn,
  ensureGameInitialized,
  ensurePlayerRegistered,
  expectError,
  findPlayerPDA,
  findResourceMintPDA,
  getPrograms,
  getProvider,
} from "./helpers/utils";

describe("1. Initialize", () => {
  const provider = getProvider();
  const programs = getPrograms();
  const admin = adminKeypair(provider);

  it("initializes game config, 6 resource mints and MagicToken mint", async () => {
    const addresses = await ensureGameInitialized(provider, programs);
    const gameConfig = await programs.resourceManager.account.gameConfig.fetch(addresses.gameConfig);

    assert.equal(gameConfig.admin.toBase58(), admin.publicKey.toBase58());
    assert.equal(gameConfig.itemPrices.length, 4);
    assert.equal(gameConfig.resourceMints.length, RESOURCE_NAMES.length);
    assert.equal(gameConfig.magicTokenMint.toBase58(), addresses.magicMint.toBase58());

    for (let index = 0; index < ITEM_PRICES.length; index += 1) {
      assert.equal(gameConfig.itemPrices[index].toNumber(), ITEM_PRICES[index]);
    }

    for (let resourceId = 0; resourceId < RESOURCE_NAMES.length; resourceId += 1) {
      const [expectedMint] = findResourceMintPDA(resourceId, programs.resourceManager.programId);
      const mintAccount = await provider.connection.getAccountInfo(expectedMint, "confirmed");
      const mintInfo = await getMint(
        provider.connection,
        expectedMint,
        "confirmed",
        TOKEN_2022_PROGRAM_ID
      );

      assert.isNotNull(mintAccount, `resource mint ${resourceId} should exist`);
      assert.equal(mintAccount?.owner.toBase58(), TOKEN_2022_PROGRAM_ID.toBase58());
      assert.equal(mintInfo.decimals, 0);
      assert.equal(mintInfo.mintAuthority?.toBase58(), addresses.mintAuthority.toBase58());
      assert.equal(gameConfig.resourceMints[resourceId].toBase58(), expectedMint.toBase58());
    }

    const magicMintInfo = await getMint(
      provider.connection,
      addresses.magicMint,
      "confirmed",
      TOKEN_2022_PROGRAM_ID
    );
    assert.equal(magicMintInfo.decimals, 0);
    assert.equal(magicMintInfo.mintAuthority?.toBase58(), addresses.magicAuthority.toBase58());
  });

  it("rejects invalid resource ids during mint creation", async () => {
    const addresses = await ensureGameInitialized(provider, programs);
    const [invalidMint] = findResourceMintPDA(99, programs.resourceManager.programId);

    await expectError(
      programs.resourceManager.methods
        .createResourceMint(99)
        .accounts({
          admin: admin.publicKey,
          gameConfig: addresses.gameConfig,
          resourceMint: invalidMint,
          mintAuthority: addresses.mintAuthority,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
          systemProgram: SystemProgram.programId,
        })
        .rpc(),
      [
        "Invalid resource ID",
        "Невалідний ідентифікатор ресурсу",
      ]
    );
  });

  it("rejects duplicate game initialization", async () => {
    const addresses = await ensureGameInitialized(provider, programs);

    await expectError(
      programs.resourceManager.methods
        .initializeGame(ITEM_PRICES.map((price) => bn(price)) as [
          anchor.BN,
          anchor.BN,
          anchor.BN,
          anchor.BN
        ])
        .accounts({
          admin: admin.publicKey,
          gameConfig: addresses.gameConfig,
          systemProgram: SystemProgram.programId,
        })
        .rpc(),
      "already in use"
    );
  });

  it("rejects duplicate MagicToken initialization", async () => {
    const addresses = await ensureGameInitialized(provider, programs);

    await expectError(
      programs.magicToken.methods
        .initializeMagicToken()
        .accounts({
          admin: admin.publicKey,
          gameConfig: addresses.gameConfig,
          magicMint: addresses.magicMint,
          magicAuthority: addresses.magicAuthority,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
          resourceManagerProgram: programs.resourceManager.programId,
          systemProgram: SystemProgram.programId,
        })
        .rpc(),
      "already in use"
    );
  });

  it("registers a player and rejects duplicate registration", async () => {
    await ensureGameInitialized(provider, programs);
    const player = await ensurePlayerRegistered(provider, programs, admin);
    const playerState = await programs.search.account.player.fetch(player);

    assert.equal(playerState.owner.toBase58(), admin.publicKey.toBase58());
    assert.equal(playerState.lastSearchTimestamp.toNumber(), 0);

    const [expectedPlayer] = findPlayerPDA(admin.publicKey, programs.search.programId);
    assert.equal(player.toBase58(), expectedPlayer.toBase58());

    await expectError(
      programs.search.methods
        .registerPlayer()
        .accounts({
          owner: admin.publicKey,
          player: expectedPlayer,
          systemProgram: SystemProgram.programId,
        })
        .rpc(),
      "already in use"
    );
  });
});
