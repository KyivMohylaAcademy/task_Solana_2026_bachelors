import * as anchor from "@coral-xyz/anchor";
import { expect } from "chai";
import {
  TOKEN_2022_PROGRAM_ID,
  ASSOCIATED_TOKEN_PROGRAM_ID,
  createAssociatedTokenAccountInstruction,
  getAccount,
  getAssociatedTokenAddressSync,
} from "@solana/spl-token";

export function runMarketplaceTests() {
  describe("marketplace program", () => {
    const provider = anchor.AnchorProvider.env();
    anchor.setProvider(provider);
    const resourceManager = anchor.workspace.resourceManager as any;
    const crafting = anchor.workspace.crafting as any;
    const itemNft = anchor.workspace.itemNft as any;
    const magicToken = anchor.workspace.magicToken as any;
    const marketplace = anchor.workspace.marketplace as any;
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
    const [magicTokenConfigPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("magic_token_config")],
      magicToken.programId
    );
    const [magicTokenAuthorityPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("magic_token_authority")],
      magicToken.programId
    );
    const [magicTokenMintPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("magic_token_mint")],
      magicToken.programId
    );
    const [marketplaceAuthorityPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("marketplace_authority")],
      marketplace.programId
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
    async function ensureMagicTokenInitialized() {
      try {
        await magicToken.account.magicTokenConfig.fetch(magicTokenConfigPda);
      } catch {
        await magicToken.methods
          .initializeMagicToken()
          .accountsStrict({
            admin: admin.publicKey,
            magicTokenConfig: magicTokenConfigPda,
            magicTokenAuthority: magicTokenAuthorityPda,
            magicTokenMint: magicTokenMintPda,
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
    it("sells crafted item, burns NFT, and rewards MagicToken", async () => {
      await ensureGameInitialized();
      await ensureMagicTokenInitialized();

      const seller = anchor.web3.Keypair.generate();
      const sig = await provider.connection.requestAirdrop(
        seller.publicKey,
        4 * anchor.web3.LAMPORTS_PER_SOL
      );
      await provider.connection.confirmTransaction(sig);
      const ownerWoodAta = await ensureAta(seller.publicKey, woodMint, seller);
      const ownerIronAta = await ensureAta(seller.publicKey, ironMint, seller);
      const ownerGoldAta = await ensureAta(seller.publicKey, goldMint, seller);
      const ownerLeatherAta = await ensureAta(seller.publicKey, leatherMint, seller);
      const ownerStoneAta = await ensureAta(seller.publicKey, stoneMint, seller);
      const ownerDiamondAta = await ensureAta(seller.publicKey, diamondMint, seller);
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

      const itemNonce = new anchor.BN(10);
      const [itemMintPda] = anchor.web3.PublicKey.findProgramAddressSync(
        [
          Buffer.from("item_mint"),
          seller.publicKey.toBuffer(),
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
        seller.publicKey,
        false,
        TOKEN_2022_PROGRAM_ID,
        ASSOCIATED_TOKEN_PROGRAM_ID
      );

      await crafting.methods
        .craftItem(0, itemNonce)
        .accountsStrict({
          owner: seller.publicKey,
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
        .signers([seller])
        .rpc();

      const ownerMagicTokenAta = await ensureAta(seller.publicKey, magicTokenMintPda, seller);
      await marketplace.methods
        .sellItem(0)
        .accountsStrict({
          owner: seller.publicKey,
          marketplaceAuthority: marketplaceAuthorityPda,
          marketplaceProgram: marketplace.programId,
          magicTokenProgram: magicToken.programId,
          magicTokenConfig: magicTokenConfigPda,
          magicTokenAuthority: magicTokenAuthorityPda,
          magicTokenMint: magicTokenMintPda,
          ownerMagicTokenAta,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
          itemMetadata: itemMetadataPda,
          itemMint: itemMintPda,
          ownerItemAta,
        })
        .signers([seller])
        .rpc();

      const nftAta = await getAccount(
        provider.connection,
        ownerItemAta,
        undefined,
        TOKEN_2022_PROGRAM_ID
      );
      const rewardAta = await getAccount(
        provider.connection,
        ownerMagicTokenAta,
        undefined,
        TOKEN_2022_PROGRAM_ID
      );

      expect(Number(nftAta.amount)).to.equal(0);
      expect(Number(rewardAta.amount)).to.equal(100);
    });

    it("fails when seller tries to sell NFT they do not own", async () => {
      await ensureGameInitialized();
      await ensureMagicTokenInitialized();

      const owner = anchor.web3.Keypair.generate();
      const attacker = anchor.web3.Keypair.generate();

      for (const kp of [owner, attacker]) {
        const sig = await provider.connection.requestAirdrop(
          kp.publicKey,
          3 * anchor.web3.LAMPORTS_PER_SOL
        );
        await provider.connection.confirmTransaction(sig);
      }

      const ownerWoodAta = await ensureAta(owner.publicKey, woodMint, owner);
      const ownerIronAta = await ensureAta(owner.publicKey, ironMint, owner);
      const ownerGoldAta = await ensureAta(owner.publicKey, goldMint, owner);
      const ownerLeatherAta = await ensureAta(owner.publicKey, leatherMint, owner);
      const ownerStoneAta = await ensureAta(owner.publicKey, stoneMint, owner);
      const ownerDiamondAta = await ensureAta(owner.publicKey, diamondMint, owner);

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

      const itemNonce = new anchor.BN(11);
      const [itemMintPda] = anchor.web3.PublicKey.findProgramAddressSync(
        [
          Buffer.from("item_mint"),
          owner.publicKey.toBuffer(),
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
        owner.publicKey,
        false,
        TOKEN_2022_PROGRAM_ID,
        ASSOCIATED_TOKEN_PROGRAM_ID
      );
      await crafting.methods
        .craftItem(0, itemNonce)
        .accountsStrict({
          owner: owner.publicKey,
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
        .signers([owner])
        .rpc();

      const attackerMagicTokenAta = await ensureAta(
        attacker.publicKey,
        magicTokenMintPda,
        attacker
      );

      let failed = false;

      try {
        await marketplace.methods
          .sellItem(0)
          .accountsStrict({
            owner: attacker.publicKey,
            marketplaceAuthority: marketplaceAuthorityPda,
            marketplaceProgram: marketplace.programId,
            magicTokenProgram: magicToken.programId,
            magicTokenConfig: magicTokenConfigPda,
            magicTokenAuthority: magicTokenAuthorityPda,
            magicTokenMint: magicTokenMintPda,
            ownerMagicTokenAta: attackerMagicTokenAta,
            tokenProgram: TOKEN_2022_PROGRAM_ID,
            itemMetadata: itemMetadataPda,
            itemMint: itemMintPda,
            ownerItemAta,
          })
          .signers([attacker])
          .rpc();
      } catch {
        failed = true;
      }
      expect(failed).to.equal(true);
    });
  });
}