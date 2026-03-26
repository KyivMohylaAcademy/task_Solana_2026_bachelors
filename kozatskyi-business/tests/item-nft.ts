import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { assert } from "chai";
import {
  getAccount,
  getAssociatedTokenAddressSync,
  getMint,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";

import { ItemNft } from "../target/types/item_nft";
import {
  getItemMetadataPda,
  getMasterEditionPda,
  getMetadataPda,
  getMetadataProgramId,
} from "./nft-helpers";

describe("item_nft", () => {
  anchor.setProvider(anchor.AnchorProvider.env());

  const provider = anchor.getProvider() as anchor.AnchorProvider;
  const program = anchor.workspace.itemNft as Program<ItemNft>;

  it("mints a single NFT with metadata accounts", async () => {
    const itemMint = anchor.web3.Keypair.generate();
    const itemMetadata = getItemMetadataPda(
      itemMint.publicKey,
      program.programId
    );
    const ownerTokenAccount = getAssociatedTokenAddressSync(
      itemMint.publicKey,
      provider.wallet.publicKey
    );
    const metadata = getMetadataPda(itemMint.publicKey);
    const masterEdition = getMasterEditionPda(itemMint.publicKey);

    await program.methods
      .createItem(0)
      .accountsStrict({
        owner: provider.wallet.publicKey,
        itemMetadata,
        itemMint: itemMint.publicKey,
        ownerTokenAccount,
        metadata,
        masterEdition,
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: anchor.utils.token.ASSOCIATED_PROGRAM_ID,
        tokenMetadataProgram: getMetadataProgramId(),
        systemProgram: anchor.web3.SystemProgram.programId,
        rent: anchor.web3.SYSVAR_RENT_PUBKEY,
      })
      .signers([itemMint])
      .rpc();

    const mint = await getMint(provider.connection, itemMint.publicKey);
    const ownerAccount = await getAccount(
      provider.connection,
      ownerTokenAccount
    );

    assert.equal(Number(mint.supply), 1);
    assert.equal(Number(ownerAccount.amount), 1);
  });
});
