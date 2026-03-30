import { assert } from "chai";
import { TOKEN_2022_PROGRAM_ID, TOKEN_PROGRAM_ID, getAccount } from "@solana/spl-token";
import { Keypair, SystemProgram } from "@solana/web3.js";

import {
  ITEM_PRICES,
  MPL_TOKEN_METADATA_PROGRAM_ID,
  RECIPES,
  SYSVAR_INSTRUCTIONS_PUBKEY,
  adminKeypair,
  airdrop,
  bn,
  buyItem,
  craftItem,
  delistItem,
  ensureAta,
  ensureGameInitialized,
  expectError,
  gatherResourcesForRecipe,
  getPrograms,
  getProvider,
  listItem,
} from "./helpers/utils";

describe("4. Marketplace", () => {
  const provider = getProvider();
  const programs = getPrograms();
  const admin = adminKeypair(provider);
  const buyer = Keypair.generate();

  let delistFlow:
    | {
        item: Awaited<ReturnType<typeof craftItem>>;
        listing: Awaited<ReturnType<typeof listItem>>;
      }
    | undefined;

  let purchaseFlow:
    | {
        item: Awaited<ReturnType<typeof craftItem>>;
        listing: Awaited<ReturnType<typeof listItem>>;
      }
    | undefined;

  before(async () => {
    await ensureGameInitialized(provider, programs);
    await airdrop(provider, buyer.publicKey);
  });

  it("lists an item at the configured game price", async () => {
    const addresses = await ensureGameInitialized(provider, programs);
    await gatherResourcesForRecipe(provider, programs, admin, RECIPES[0]);

    const item = await craftItem(provider, programs, admin, 0);
    const listing = await listItem(provider, programs, admin, item);
    const listingState = await programs.marketplace.account.listing.fetch(listing.listing);

    assert.equal(listingState.seller.toBase58(), admin.publicKey.toBase58());
    assert.equal(listingState.nftMint.toBase58(), item.mint.publicKey.toBase58());
    assert.equal(listingState.itemType, 0);
    assert.equal(listingState.price.toNumber(), ITEM_PRICES[0]);

    const sellerNftAccount = await getAccount(provider.connection, item.tokenAccount, "confirmed");
    const escrowNftAccount = await getAccount(
      provider.connection,
      listing.escrowNftAccount,
      "confirmed"
    );

    assert.equal(Number(sellerNftAccount.amount), 0);
    assert.equal(Number(escrowNftAccount.amount), 1);

    delistFlow = { item, listing };
    assert.equal(escrowNftAccount.owner.toBase58(), addresses.marketplaceAuthority.toBase58());
  });

  it("rejects direct NFT burning outside the marketplace CPI path", async () => {
    assert.isDefined(delistFlow);
    const flow = delistFlow!;
    const addresses = await ensureGameInitialized(provider, programs);

    await expectError(
      programs.itemNft.methods
        .burnItem()
        .accounts({
          refundReceiver: admin.publicKey,
          marketplaceAuthority: addresses.marketplaceAuthority,
          nftMint: flow.item.mint.publicKey,
          nftTokenAccount: flow.listing.escrowNftAccount,
          metadataAccount: flow.item.metadataAccount,
          masterEdition: flow.item.masterEdition,
          itemMetadata: flow.item.itemMetadata,
          mplTokenMetadataProgram: MPL_TOKEN_METADATA_PROGRAM_ID,
          sysvarInstructions: SYSVAR_INSTRUCTIONS_PUBKEY,
          tokenProgram: TOKEN_PROGRAM_ID,
          systemProgram: SystemProgram.programId,
        })
        .rpc(),
      ["Unauthorized caller", "Signature verification failed"]
    );
  });

  it("rejects delisting by a non-seller", async () => {
    assert.isDefined(delistFlow);
    const flow = delistFlow!;
    const addresses = await ensureGameInitialized(provider, programs);

    await expectError(
      programs.marketplace.methods
        .delistItem()
        .accounts({
          seller: buyer.publicKey,
          nftMint: flow.item.mint.publicKey,
          listing: flow.listing.listing,
          marketplaceAuthority: addresses.marketplaceAuthority,
          escrowNftAccount: flow.listing.escrowNftAccount,
          sellerNftAccount: flow.item.tokenAccount,
          tokenProgram: TOKEN_PROGRAM_ID,
        })
        .signers([buyer])
        .rpc(),
      "Not the seller"
    );
  });

  it("allows the seller to delist and recover the NFT", async () => {
    assert.isDefined(delistFlow);
    const flow = delistFlow!;

    await delistItem(
      provider,
      programs,
      admin,
      flow.item,
      flow.listing.listing,
      flow.listing.escrowNftAccount
    );

    const sellerNftAccount = await getAccount(provider.connection, flow.item.tokenAccount, "confirmed");
    const listingAccount = await provider.connection.getAccountInfo(flow.listing.listing, "confirmed");
    const escrowAccount = await provider.connection.getAccountInfo(
      flow.listing.escrowNftAccount,
      "confirmed"
    );

    assert.equal(Number(sellerNftAccount.amount), 1);
    assert.isNull(listingAccount);
    assert.isNull(escrowAccount);
  });

  it("rejects direct MagicToken minting outside the marketplace CPI path", async () => {
    const addresses = await ensureGameInitialized(provider, programs);
    const sellerMagicAccount = await ensureAta(
      provider,
      admin,
      addresses.magicMint,
      admin.publicKey,
      TOKEN_2022_PROGRAM_ID
    );

    await expectError(
      programs.magicToken.methods
        .mintMagicToken(bn(1))
        .accounts({
          magicMint: addresses.magicMint,
          tokenAccount: sellerMagicAccount,
          magicAuthority: addresses.magicAuthority,
          marketplaceAuthority: addresses.marketplaceAuthority,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
        })
        .rpc(),
      ["Unauthorized", "Signature verification failed"]
    );
  });

  it("burns the sold NFT and rewards the seller with MagicToken", async () => {
    const addresses = await ensureGameInitialized(provider, programs);
    await gatherResourcesForRecipe(provider, programs, admin, RECIPES[1]);

    const item = await craftItem(provider, programs, admin, 1);
    const listing = await listItem(provider, programs, admin, item);
    purchaseFlow = { item, listing };

    const sellerMagicAccount = await ensureAta(
      provider,
      admin,
      addresses.magicMint,
      admin.publicKey,
      TOKEN_2022_PROGRAM_ID
    );
    const balanceBefore = await getAccount(provider.connection, sellerMagicAccount, "confirmed", TOKEN_2022_PROGRAM_ID);

    await buyItem(
      provider,
      programs,
      buyer,
      admin.publicKey,
      purchaseFlow.item,
      purchaseFlow.listing.listing,
      purchaseFlow.listing.escrowNftAccount
    );

    const balanceAfter = await getAccount(
      provider.connection,
      sellerMagicAccount,
      "confirmed",
      TOKEN_2022_PROGRAM_ID
    );
    const listingAccount = await provider.connection.getAccountInfo(
      purchaseFlow.listing.listing,
      "confirmed"
    );
    const itemMetadataAccount = await provider.connection.getAccountInfo(
      purchaseFlow.item.itemMetadata,
      "confirmed"
    );
    const escrowAccount = await provider.connection.getAccountInfo(
      purchaseFlow.listing.escrowNftAccount,
      "confirmed"
    );

    assert.equal(
      Number(balanceAfter.amount) - Number(balanceBefore.amount),
      ITEM_PRICES[1]
    );
    assert.isNull(listingAccount);
    assert.isNull(itemMetadataAccount);
    assert.isNull(escrowAccount);
  });
});
