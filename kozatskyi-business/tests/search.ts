import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { assert } from "chai";
import { AccountMeta } from "@solana/web3.js";
import { getAccount, TOKEN_2022_PROGRAM_ID } from "@solana/spl-token";

import { ResourceManager } from "../target/types/resource_manager";
import { Search } from "../target/types/search";
import {
  allowAlreadyProcessed,
  createAtaAllowAlreadyProcessed,
  initializeGameIfNeeded,
} from "./helpers";

type AnchorWalletWithPayer = anchor.Wallet & { payer: anchor.web3.Keypair };

describe("search", () => {
  anchor.setProvider(anchor.AnchorProvider.env());

  const provider = anchor.getProvider() as anchor.AnchorProvider;
  const resourceManagerProgram = anchor.workspace
    .resourceManager as Program<ResourceManager>;
  const program = anchor.workspace.search as Program<Search>;

  const [playerPda] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("player"), provider.wallet.publicKey.toBuffer()],
    program.programId
  );

  it("initializes a player cooldown account", async () => {
    await program.methods
      .initializePlayer()
      .accountsStrict({
        owner: provider.wallet.publicKey,
        player: playerPda,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    const player = await program.account.player.fetch(playerPda);

    assert.isTrue(player.owner.equals(provider.wallet.publicKey));
    assert.equal(player.lastSearchTimestamp.toNumber(), 0);
  });

  it("mints three searched resources and rejects an immediate second search", async () => {
    const { account: gameConfig, gameConfig: gameConfigPda } =
      await initializeGameIfNeeded(provider, resourceManagerProgram);
    const payer = provider.wallet as AnchorWalletWithPayer;

    const tokenAccounts = await Promise.all(
      gameConfig.resourceMints.map((mint) =>
        createAtaAllowAlreadyProcessed(
          provider,
          payer.payer,
          mint,
          provider.wallet.publicKey,
          TOKEN_2022_PROGRAM_ID
        )
      )
    );

    const balancesBefore = await Promise.all(
      tokenAccounts.map((account) =>
        getAccount(
          provider.connection,
          account,
          undefined,
          TOKEN_2022_PROGRAM_ID
        )
      )
    );
    const remainingAccounts: AccountMeta[] = [
      ...gameConfig.resourceMints.map((pubkey) => ({
        pubkey,
        isSigner: false,
        isWritable: true,
      })),
      ...tokenAccounts.map((pubkey) => ({
        pubkey,
        isSigner: false,
        isWritable: true,
      })),
    ];

    await allowAlreadyProcessed(
      program.methods
        .searchResources()
        .accountsStrict({
          owner: provider.wallet.publicKey,
          player: playerPda,
          gameConfig: gameConfigPda,
          resourceManagerProgram: resourceManagerProgram.programId,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
        })
        .remainingAccounts(remainingAccounts)
        .rpc()
    );

    const player = await program.account.player.fetch(playerPda);
    assert.isAbove(player.lastSearchTimestamp.toNumber(), 0);

    const balancesAfter = await Promise.all(
      tokenAccounts.map((account) =>
        getAccount(
          provider.connection,
          account,
          undefined,
          TOKEN_2022_PROGRAM_ID
        )
      )
    );

    const mintedAmount = balancesAfter.reduce(
      (sum, account, index) =>
        sum + Number(account.amount - balancesBefore[index].amount),
      0
    );
    assert.equal(mintedAmount, 3);

    try {
      await program.methods
        .searchResources()
        .accountsStrict({
          owner: provider.wallet.publicKey,
          player: playerPda,
          gameConfig: gameConfigPda,
          resourceManagerProgram: resourceManagerProgram.programId,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
        })
        .remainingAccounts(remainingAccounts)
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
