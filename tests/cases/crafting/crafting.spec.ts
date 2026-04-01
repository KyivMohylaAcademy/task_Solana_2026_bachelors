import * as anchor from "@coral-xyz/anchor";
import { expect } from "chai";
import {
  TOKEN_2022_PROGRAM_ID,
  ASSOCIATED_TOKEN_PROGRAM_ID,
  createAssociatedTokenAccountInstruction,
  getAccount,
  getAssociatedTokenAddressSync,
} from "@solana/spl-token";

export function runCraftingTests() {
  describe("crafting program", () => {
    const provider = anchor.AnchorProvider.env();
    anchor.setProvider(provider);

    const resourceManager = anchor.workspace.resourceManager as any;
    const crafting = anchor.workspace.crafting as any;
    const itemNft = anchor.workspace.itemNft as any;
    const admin = provider.wallet;
    const [gameConfigPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("game_config")],
      resourceManager.programId
    );
    const [resourceAuthorityPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("resource_authority")],
      resourceManager.programId
    );
    const [itemMintAuthorityPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("item_mint_authority")],
      itemNft.programId
    );
    const findResourceMint = (seed: string) =>
      anchor.web3.PublicKey.findProgramAddressSync(
        [Buffer.from("mint"), Buffer.from(seed)],
        resourceManager.programId
      )[0];

    const woodMint = findResourceMint("wood");
    const ironMint = findResourceMint("iron");
    const goldMint = findResourceMint("gold");
    const leatherMint = findResourceMint("leat");
    const stoneMint = findResourceMint("ston");
    const diamondMint = findResourceMint("diam");

    async function ensureGameInitialized() {
      try {
        await resourceManager.account.gameConfig.fetch(gameConfigPda);
      } catch {
        await resourceManager.methods
          .initializeGame([
            new anchor.BN(100),
            new anchor.BN(200),
            new anchor.BN(300),
            new anchor.BN(400),
          ])
          .accountsStrict({
            gameConfig: gameConfigPda,
            admin: admin.publicKey,
            resourceAuthority: resourceAuthorityPda,
            woodMint,
            ironMint,
            goldMint,
            leatherMint,
            stoneMint,
            diamondMint,
            tokenProgram: TOKEN_2022_PROGRAM_ID,
            systemProgram: anchor.web3.SystemProgram.programId,
          })
          .rpc();
      }
    }

    async function ensureAta(
      owner: anchor.web3.PublicKey,
      mint: anchor.web3.PublicKey,
      signer?: anchor.web3.Keypair
    ) {
      const ata = getAssociatedTokenAddressSync(
        mint,
        owner,
        false,
        TOKEN_2022_PROGRAM_ID,
        ASSOCIATED_TOKEN_PROGRAM_ID
      );

      try {
        await getAccount(provider.connection, ata, undefined, TOKEN_2022_PROGRAM_ID);
      } catch {
        const tx = new anchor.web3.Transaction().add(
          createAssociatedTokenAccountInstruction(
            (signer ?? admin).publicKey,
            ata,
            owner,
            mint,
            TOKEN_2022_PROGRAM_ID,
            ASSOCIATED_TOKEN_PROGRAM_ID
          )
        );
        await provider.sendAndConfirm(tx, signer ? [signer] : []);
      }

      return ata;
    }

    it("crafts sabre NFT by burning required resources", async () => {
      await ensureGameInitialized();

      const crafter = anchor.web3.Keypair.generate();
      const sig = await provider.connection.requestAirdrop(
        crafter.publicKey,
        3 * anchor.web3.LAMPORTS_PER_SOL
      );
      await provider.connection.confirmTransaction(sig);
      const ownerWoodAta = await ensureAta(crafter.publicKey, woodMint, crafter);
      const ownerIronAta = await ensureAta(crafter.publicKey, ironMint, crafter);
      const ownerGoldAta = await ensureAta(crafter.publicKey, goldMint, crafter);
      const ownerLeatherAta = await ensureAta(crafter.publicKey, leatherMint, crafter);
      const ownerStoneAta = await ensureAta(crafter.publicKey, stoneMint, crafter);
      const ownerDiamondAta = await ensureAta(crafter.publicKey, diamondMint, crafter);
      await resourceManager.methods
        .mintResource(0, new anchor.BN(1))
        .accountsStrict({
          gameConfig: gameConfigPda,
          admin: admin.publicKey,
          resourceAuthority: resourceAuthorityPda,
          resourceMint: woodMint,
          ownerResourceAta: ownerWoodAta,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
        })
        .rpc();

      await resourceManager.methods
        .mintResource(1, new anchor.BN(3))
        .accountsStrict({
          gameConfig: gameConfigPda,
          admin: admin.publicKey,
          resourceAuthority: resourceAuthorityPda,
          resourceMint: ironMint,
          ownerResourceAta: ownerIronAta,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
        })
        .rpc();

      await resourceManager.methods
        .mintResource(3, new anchor.BN(1))
        .accountsStrict({
          gameConfig: gameConfigPda,
          admin: admin.publicKey,
          resourceAuthority: resourceAuthorityPda,
          resourceMint: leatherMint,
          ownerResourceAta: ownerLeatherAta,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
        })
        .rpc();

      const itemNonce = new anchor.BN(1);
      const [itemMintPda] = anchor.web3.PublicKey.findProgramAddressSync(
        [
          Buffer.from("item_mint"),
          crafter.publicKey.toBuffer(),
          itemNonce.toArrayLike(Buffer, "le", 8),
        ],
        itemNft.programId
      );
      const [itemMetadataPda] = anchor.web3.PublicKey.findProgramAddressSync(
        [Buffer.from("item_metadata"), itemMintPda.toBuffer()],
        itemNft.programId
      );
      const ownerItemAta = getAssociatedTokenAddressSync(
        itemMintPda,
        crafter.publicKey,
        false,
        TOKEN_2022_PROGRAM_ID,
        ASSOCIATED_TOKEN_PROGRAM_ID
      );

      await crafting.methods
        .craftItem(0, itemNonce)
        .accountsStrict({
          owner: crafter.publicKey,
          resourceManagerProgram: resourceManager.programId,
          itemNftProgram: itemNft.programId,
          gameConfig: gameConfigPda,
          itemMetadata: itemMetadataPda,
          itemMintAuthority: itemMintAuthorityPda,
          itemMint: itemMintPda,
          ownerItemAta,
          woodMint,
          ironMint,
          goldMint,
          leatherMint,
          stoneMint,
          diamondMint,
          ownerWoodAta,
          ownerIronAta,
          ownerGoldAta,
          ownerLeatherAta,
          ownerStoneAta,
          ownerDiamondAta,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          systemProgram: anchor.web3.SystemProgram.programId,
        })
        .signers([crafter])
        .rpc();

      const woodAcc = await getAccount(
        provider.connection,
        ownerWoodAta,
        undefined,
        TOKEN_2022_PROGRAM_ID
      );
      const ironAcc = await getAccount(
        provider.connection,
        ownerIronAta,
        undefined,
        TOKEN_2022_PROGRAM_ID
      );
      const leatherAcc = await getAccount(
        provider.connection,
        ownerLeatherAta,
        undefined,
        TOKEN_2022_PROGRAM_ID
      );
      const itemAcc = await getAccount(
        provider.connection,
        ownerItemAta,
        undefined,
        TOKEN_2022_PROGRAM_ID
      );
      const itemMetadata = await itemNft.account.itemMetadata.fetch(itemMetadataPda);

      expect(Number(woodAcc.amount)).to.equal(0);
      expect(Number(ironAcc.amount)).to.equal(0);
      expect(Number(leatherAcc.amount)).to.equal(0);
      expect(Number(itemAcc.amount)).to.equal(1);
      expect(itemMetadata.itemType).to.equal(0);
      expect(itemMetadata.owner.toBase58()).to.equal(crafter.publicKey.toBase58());
      expect(itemMetadata.mint.toBase58()).to.equal(itemMintPda.toBase58());
    });

    it("fails to craft when resources are insufficient", async () => {
      await ensureGameInitialized();

      const crafter = anchor.web3.Keypair.generate();
      const sig = await provider.connection.requestAirdrop(
        crafter.publicKey,
        2 * anchor.web3.LAMPORTS_PER_SOL
      );
      await provider.connection.confirmTransaction(sig);

      const ownerWoodAta = await ensureAta(crafter.publicKey, woodMint, crafter);
      const ownerIronAta = await ensureAta(crafter.publicKey, ironMint, crafter);
      const ownerGoldAta = await ensureAta(crafter.publicKey, goldMint, crafter);
      const ownerLeatherAta = await ensureAta(crafter.publicKey, leatherMint, crafter);
      const ownerStoneAta = await ensureAta(crafter.publicKey, stoneMint, crafter);
      const ownerDiamondAta = await ensureAta(crafter.publicKey, diamondMint, crafter);
      const itemNonce = new anchor.BN(2);
      const [itemMintPda] = anchor.web3.PublicKey.findProgramAddressSync(
        [
          Buffer.from("item_mint"),
          crafter.publicKey.toBuffer(),
          itemNonce.toArrayLike(Buffer, "le", 8),
        ],
        itemNft.programId
      );
      const [itemMetadataPda] = anchor.web3.PublicKey.findProgramAddressSync(
        [Buffer.from("item_metadata"), itemMintPda.toBuffer()],
        itemNft.programId
      );
      const ownerItemAta = getAssociatedTokenAddressSync(
        itemMintPda,
        crafter.publicKey,
        false,
        TOKEN_2022_PROGRAM_ID,
        ASSOCIATED_TOKEN_PROGRAM_ID
      );
      let failed = false;

      try {
        await crafting.methods
          .craftItem(0, itemNonce)
          .accountsStrict({
            owner: crafter.publicKey,
            resourceManagerProgram: resourceManager.programId,
            itemNftProgram: itemNft.programId,
            gameConfig: gameConfigPda,
            itemMetadata: itemMetadataPda,
            itemMintAuthority: itemMintAuthorityPda,
            itemMint: itemMintPda,
            ownerItemAta,
            woodMint,
            ironMint,
            goldMint,
            leatherMint,
            stoneMint,
            diamondMint,
            ownerWoodAta,
            ownerIronAta,
            ownerGoldAta,
            ownerLeatherAta,
            ownerStoneAta,
            ownerDiamondAta,
            tokenProgram: TOKEN_2022_PROGRAM_ID,
            associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
            systemProgram: anchor.web3.SystemProgram.programId,
          })
          .signers([crafter])
          .rpc();
      } catch {
        failed = true;
      }
      expect(failed).to.equal(true);
    });
  });
}