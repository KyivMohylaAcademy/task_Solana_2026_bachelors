import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { assert } from "chai";
import {
  getAccount,
  getAssociatedTokenAddressSync,
  getMint,
  transferChecked,
  TOKEN_2022_PROGRAM_ID,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";

import { Crafting } from "../target/types/crafting";
import { ResourceManager } from "../target/types/resource_manager";
import { Search } from "../target/types/search";
import {
  createAtaAllowAlreadyProcessed,
  fundWallet,
  initializeGameIfNeeded,
} from "./helpers";
import {
  getItemMetadataPda,
  getMasterEditionPda,
  getMetadataPda,
  getMetadataProgramId,
} from "./nft-helpers";

type AnchorWalletWithPayer = anchor.Wallet & { payer: anchor.web3.Keypair };

describe("crafting", () => {
  anchor.setProvider(anchor.AnchorProvider.env());

  const provider = anchor.getProvider() as anchor.AnchorProvider;
  const payer = provider.wallet as AnchorWalletWithPayer;
  const resourceManagerProgram = anchor.workspace
    .resourceManager as Program<ResourceManager>;
  const searchProgram = anchor.workspace.search as Program<Search>;
  const craftingProgram = anchor.workspace.crafting as Program<Crafting>;
  const itemNftProgram = anchor.workspace.itemNft as Program;
  const metadataProgramId = getMetadataProgramId();

  it("burns recipe resources and mints the crafted NFT", async () => {
    const { account: gameConfig, gameConfig: gameConfigPda } =
      await initializeGameIfNeeded(provider, resourceManagerProgram);

    const crafterTokenAccounts = await Promise.all(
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

    await gatherRecipeResources(
      provider,
      searchProgram,
      gameConfigPda,
      gameConfig.resourceMints,
      crafterTokenAccounts
    );

    const itemMint = anchor.web3.Keypair.generate();
    const itemMetadata = getItemMetadataPda(
      itemMint.publicKey,
      itemNftProgram.programId
    );
    const ownerItemTokenAccount = getAssociatedTokenAddressSync(
      itemMint.publicKey,
      provider.wallet.publicKey
    );
    const metadata = getMetadataPda(itemMint.publicKey);
    const masterEdition = getMasterEditionPda(itemMint.publicKey);

    const resourceBalancesBefore = await Promise.all(
      crafterTokenAccounts.map((account) =>
        getAccount(
          provider.connection,
          account,
          undefined,
          TOKEN_2022_PROGRAM_ID
        )
      )
    );

    await craftingProgram.methods
      .craftItem(0)
      .preInstructions([
        anchor.web3.ComputeBudgetProgram.setComputeUnitLimit({
          units: 400_000,
        }),
      ])
      .accountsStrict({
        owner: provider.wallet.publicKey,
        gameConfig: gameConfigPda,
        itemNftProgram: itemNftProgram.programId,
        itemMetadata,
        itemMint: itemMint.publicKey,
        ownerItemTokenAccount,
        metadata,
        masterEdition,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
        itemTokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: anchor.utils.token.ASSOCIATED_PROGRAM_ID,
        tokenMetadataProgram: metadataProgramId,
        systemProgram: anchor.web3.SystemProgram.programId,
        rent: anchor.web3.SYSVAR_RENT_PUBKEY,
      })
      .remainingAccounts([
        ...gameConfig.resourceMints.map((pubkey) => ({
          pubkey,
          isSigner: false,
          isWritable: true,
        })),
        ...crafterTokenAccounts.map((pubkey) => ({
          pubkey,
          isSigner: false,
          isWritable: true,
        })),
      ])
      .signers([itemMint])
      .rpc();

    const resourceBalancesAfter = await Promise.all(
      crafterTokenAccounts.map((account) =>
        getAccount(
          provider.connection,
          account,
          undefined,
          TOKEN_2022_PROGRAM_ID
        )
      )
    );
    const craftedMint = await getMint(provider.connection, itemMint.publicKey);
    const craftedTokenAccount = await getAccount(
      provider.connection,
      ownerItemTokenAccount
    );

    assert.equal(
      Number(
        resourceBalancesBefore[0].amount - resourceBalancesAfter[0].amount
      ),
      1
    );
    assert.equal(
      Number(
        resourceBalancesBefore[1].amount - resourceBalancesAfter[1].amount
      ),
      3
    );
    assert.equal(
      Number(
        resourceBalancesBefore[3].amount - resourceBalancesAfter[3].amount
      ),
      1
    );
    assert.equal(Number(craftedMint.supply), 1);
    assert.equal(Number(craftedTokenAccount.amount), 1);
  });
});

async function gatherRecipeResources(
  provider: anchor.AnchorProvider,
  searchProgram: Program<Search>,
  gameConfigPda: anchor.web3.PublicKey,
  resourceMints: anchor.web3.PublicKey[],
  crafterTokenAccounts: anchor.web3.PublicKey[]
) {
  const target = [1, 3, 0, 1, 0, 0];
  const collected = [0, 0, 0, 0, 0, 0];
  const remainingAccounts = (tokenAccounts: anchor.web3.PublicKey[]) => [
    ...resourceMints.map((pubkey) => ({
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

  for (let attempt = 0; attempt < 16; attempt += 1) {
    if (target.every((amount, index) => collected[index] >= amount)) {
      return;
    }

    const searcher = anchor.web3.Keypair.generate();
    await fundWallet(provider, searcher.publicKey, 2_000_000_000);

    const [playerPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("player"), searcher.publicKey.toBuffer()],
      searchProgram.programId
    );

    const searcherTokenAccounts = await Promise.all(
      resourceMints.map((mint) =>
        createAtaAllowAlreadyProcessed(
          provider,
          (provider.wallet as AnchorWalletWithPayer).payer,
          mint,
          searcher.publicKey,
          TOKEN_2022_PROGRAM_ID
        )
      )
    );

    await searchProgram.methods
      .initializePlayer()
      .accountsStrict({
        owner: searcher.publicKey,
        player: playerPda,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([searcher])
      .rpc();

    await searchProgram.methods
      .searchResources()
      .accountsStrict({
        owner: searcher.publicKey,
        player: playerPda,
        gameConfig: gameConfigPda,
        resourceManagerProgram: anchor.workspace.resourceManager.programId,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
      })
      .remainingAccounts(remainingAccounts(searcherTokenAccounts))
      .signers([searcher])
      .rpc();

    const balances = await Promise.all(
      searcherTokenAccounts.map((account) =>
        getAccount(
          provider.connection,
          account,
          undefined,
          TOKEN_2022_PROGRAM_ID
        )
      )
    );

    for (let index = 0; index < balances.length; index += 1) {
      if (collected[index] >= target[index] || balances[index].amount === 0n) {
        continue;
      }

      const needed = BigInt(target[index] - collected[index]);
      const transferable =
        balances[index].amount < needed ? balances[index].amount : needed;
      if (transferable === 0n) {
        continue;
      }

      await transferChecked(
        provider.connection,
        searcher,
        searcherTokenAccounts[index],
        resourceMints[index],
        crafterTokenAccounts[index],
        searcher.publicKey,
        Number(transferable),
        0,
        undefined,
        undefined,
        TOKEN_2022_PROGRAM_ID
      );

      collected[index] += Number(transferable);
    }
  }

  assert.fail("failed to gather enough resources for the recipe");
}
