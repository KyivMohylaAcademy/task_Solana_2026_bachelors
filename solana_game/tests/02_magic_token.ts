import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import * as splToken from "@solana/spl-token";
import { assert } from "chai";
import { Keypair } from "@solana/web3.js";
import { MagicToken } from "../target/types/magic_token";

import { findMagicMintAuth } from "./helpers/pdas";
import { airdrop } from "./helpers/utils";
import { ctx } from "./helpers/ctx";

describe("magic_token", () => {
  it("mint_magic_token: direct call (not via marketplace CPI) is rejected with UnauthorizedCaller", async () => {
    const connection = anchor.AnchorProvider.env().connection;
    const mtProgram = anchor.workspace.MagicToken as Program<MagicToken>;
    const fakeAuth = Keypair.generate();
    await airdrop(connection, fakeAuth.publicKey, 1e9);
    const [magicMintAuthPda] = findMagicMintAuth();

    try {
      await mtProgram.methods.mintMagicToken(new anchor.BN(1))
        .accounts({
          callerAuthority: fakeAuth.publicKey,
          gameConfig: ctx.gameConfigPda,
          mintAuthority: magicMintAuthPda,
          mint: ctx.magicTokenMint,
          recipientAta: ctx.playerMagicAta,
          tokenProgram: splToken.TOKEN_2022_PROGRAM_ID,
        })
        .signers([fakeAuth])
        .rpc();
      assert.fail("expected UnauthorizedCaller");
    } catch (err: any) {
      assert.include(err.message, "UnauthorizedCaller");
    }
  });
});
