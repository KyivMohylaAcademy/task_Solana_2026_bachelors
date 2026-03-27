import * as anchor from "@coral-xyz/anchor";
import { BN, Program } from "@coral-xyz/anchor";
import { assert } from "chai";
import {
  getAccount,
  getAssociatedTokenAddressSync,
  transferChecked,
  TOKEN_2022_PROGRAM_ID,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";

import { Crafting } from "../target/types/crafting";
import { MagicToken } from "../target/types/magic_token";
import { Marketplace } from "../target/types/marketplace";
import { ResourceManager } from "../target/types/resource_manager";
import { Search } from "../target/types/search";
import {
  allowAlreadyProcessed,
  createAtaAllowAlreadyProcessed,
  fundWallet,
  getMagicTokenAuthorityPda,
  getMarketplaceAuthorityPda,
  initializeGameIfNeeded,
  ITEM_PRICES,
} from "./helpers";
import {
  getItemMetadataPda,
  getMasterEditionPda,
  getMetadataPda,
  getMetadataProgramId,
} from "./nft-helpers";

type AnchorWalletWithPayer = anchor.Wallet & { payer: anchor.web3.Keypair };

describe("marketplace", () => {
  anchor.setProvider(anchor.AnchorProvider.env());

  const provider = anchor.getProvider() as anchor.AnchorProvider;
  const payer = provider.wallet as AnchorWalletWithPayer;
  const resourceManagerProgram = anchor.workspace
    .resourceManager as Program<ResourceManager>;
  const searchProgram = anchor.workspace.search as Program<Search>;
  const craftingProgram = anchor.workspace.crafting as Program<Crafting>;
  const itemNftProgram = anchor.workspace.itemNft as Program;
  const magicTokenProgram = anchor.workspace.magicToken as Program<MagicToken>;
  const marketplaceProgram = anchor.workspace
    .marketplace as Program<Marketplace>;

  it("burns a sold item NFT and pays MagicToken", async () => {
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

    await allowAlreadyProcessed(
      craftingProgram.methods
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
          tokenMetadataProgram: getMetadataProgramId(),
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
        .rpc()
    );

    const ownerMagicTokenAccount = await createAtaAllowAlreadyProcessed(
      provider,
      payer.payer,
      gameConfig.magicTokenMint,
      provider.wallet.publicKey,
      TOKEN_2022_PROGRAM_ID
    );
    const marketplaceAuthority = getMarketplaceAuthorityPda(
      marketplaceProgram.programId
    );
    const magicTokenAuthority = getMagicTokenAuthorityPda(
      magicTokenProgram.programId
    );
    const magicBalanceBefore = await getAccount(
      provider.connection,
      ownerMagicTokenAccount,
      undefined,
      TOKEN_2022_PROGRAM_ID
    );

    await allowAlreadyProcessed(
      marketplaceProgram.methods
        .sellItem()
        .preInstructions([
          anchor.web3.ComputeBudgetProgram.setComputeUnitLimit({
            units: 250_000,
          }),
        ])
        .accountsStrict({
          owner: provider.wallet.publicKey,
          marketplaceAuthority,
          gameConfig: gameConfigPda,
          itemNftProgram: itemNftProgram.programId,
          magicTokenProgram: magicTokenProgram.programId,
          itemMetadata,
          itemMint: itemMint.publicKey,
          ownerItemTokenAccount,
          magicTokenAuthority,
          magicTokenMint: gameConfig.magicTokenMint,
          ownerMagicTokenAccount,
          itemTokenProgram: TOKEN_PROGRAM_ID,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
        })
        .rpc()
    );

    const ownerItemAccountAfter = await getAccount(
      provider.connection,
      ownerItemTokenAccount
    );
    const magicBalanceAfter = await getAccount(
      provider.connection,
      ownerMagicTokenAccount,
      undefined,
      TOKEN_2022_PROGRAM_ID
    );

    assert.equal(Number(ownerItemAccountAfter.amount), 0);
    assert.equal(
      Number(magicBalanceAfter.amount - magicBalanceBefore.amount),
      ITEM_PRICES[0].toNumber()
    );
  });

  it("rejects direct MagicToken minting outside marketplace", async () => {
    const { account: gameConfig, gameConfig: gameConfigPda } =
      await initializeGameIfNeeded(provider, resourceManagerProgram);

    const ownerMagicTokenAccount = await createAtaAllowAlreadyProcessed(
      provider,
      payer.payer,
      gameConfig.magicTokenMint,
      provider.wallet.publicKey,
      TOKEN_2022_PROGRAM_ID
    );
    const magicTokenAuthority = getMagicTokenAuthorityPda(
      magicTokenProgram.programId
    );

    try {
      await magicTokenProgram.methods
        .mintMagicToken(new BN(5))
        .accountsStrict({
          callerAuthority: provider.wallet.publicKey,
          owner: provider.wallet.publicKey,
          gameConfig: gameConfigPda,
          magicTokenAuthority,
          magicTokenMint: gameConfig.magicTokenMint,
          recipientTokenAccount: ownerMagicTokenAccount,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
        })
        .rpc();

      assert.fail("expected unauthorized mint failure");
    } catch (error) {
      assert.include(
        `${error}`,
        "Only the marketplace program may mint MagicToken",
        "unexpected error when minting MagicToken directly"
      );
    }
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

    await allowAlreadyProcessed(
      searchProgram.methods
        .initializePlayer()
        .accountsStrict({
          owner: searcher.publicKey,
          player: playerPda,
          systemProgram: anchor.web3.SystemProgram.programId,
        })
        .signers([searcher])
        .rpc()
    );

    await allowAlreadyProcessed(
      searchProgram.methods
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
        .rpc()
    );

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
