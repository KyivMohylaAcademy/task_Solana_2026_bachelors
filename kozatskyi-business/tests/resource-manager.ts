import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { assert } from "chai";
import { PublicKey } from "@solana/web3.js";
import { getMint, TOKEN_2022_PROGRAM_ID } from "@solana/spl-token";

import { ResourceManager } from "../target/types/resource_manager";
import {
  getGameConfigPda,
  getMagicTokenAuthorityPda,
  initializeGameIfNeeded,
  ITEM_PRICES,
} from "./helpers";

describe("resource_manager", () => {
  anchor.setProvider(anchor.AnchorProvider.env());

  const provider = anchor.getProvider() as anchor.AnchorProvider;
  const program = anchor.workspace.resourceManager as Program<ResourceManager>;

  it("initializes the game config and Token-2022 mints", async () => {
    const { account, gameConfig } = await initializeGameIfNeeded(
      provider,
      program
    );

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
      ITEM_PRICES.map((value) => value.toNumber())
    );
    assert.equal(account.resourceMints.length, 6);
    assert.isFalse(account.magicTokenMint.equals(PublicKey.default));

    const woodMint = await getMint(
      provider.connection,
      account.resourceMints[0],
      undefined,
      TOKEN_2022_PROGRAM_ID
    );
    const magicMint = await getMint(
      provider.connection,
      account.magicTokenMint,
      undefined,
      TOKEN_2022_PROGRAM_ID
    );
    assert.equal(woodMint.decimals, 0);
    assert.isTrue(woodMint.mintAuthority?.equals(gameConfig) ?? false);
    assert.isTrue(
      magicMint.mintAuthority?.equals(
        getMagicTokenAuthorityPda(anchor.workspace.magicToken.programId)
      ) ?? false
    );
  });
});
