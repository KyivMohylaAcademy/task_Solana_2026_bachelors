import * as anchor from "@coral-xyz/anchor";
import { expect } from "chai";
import {
  TOKEN_2022_PROGRAM_ID,
  ASSOCIATED_TOKEN_PROGRAM_ID,
  createAssociatedTokenAccountInstruction,
  getAccount,
  getAssociatedTokenAddressSync,
} from "@solana/spl-token";

export function runResourceManagerTests() {
  describe("resource_manager program", () => {
    const provider = anchor.AnchorProvider.env();
    anchor.setProvider(provider);

    const resourceManager = anchor.workspace.resourceManager as any;
    const admin = provider.wallet;

    const [gameConfigPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("game_config")],
      resourceManager.programId
    );

    const [resourceAuthorityPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("resource_authority")],
      resourceManager.programId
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

    it("initializes game config and stores all 6 resource mints", async () => {
      await ensureGameInitialized();

      const config = await resourceManager.account.gameConfig.fetch(gameConfigPda);

      expect(config.admin.toBase58()).to.equal(admin.publicKey.toBase58());
      expect(config.resourceMints[0].toBase58()).to.equal(woodMint.toBase58());
      expect(config.resourceMints[1].toBase58()).to.equal(ironMint.toBase58());
      expect(config.resourceMints[2].toBase58()).to.equal(goldMint.toBase58());
      expect(config.resourceMints[3].toBase58()).to.equal(leatherMint.toBase58());
      expect(config.resourceMints[4].toBase58()).to.equal(stoneMint.toBase58());
      expect(config.resourceMints[5].toBase58()).to.equal(diamondMint.toBase58());

      expect(config.itemPrices[0].toNumber()).to.equal(100);
      expect(config.itemPrices[1].toNumber()).to.equal(200);
      expect(config.itemPrices[2].toNumber()).to.equal(300);
      expect(config.itemPrices[3].toNumber()).to.equal(400);
    });

    it("mints wood to user's ATA", async () => {
      await ensureGameInitialized();

      const user = anchor.web3.Keypair.generate();
      const sig = await provider.connection.requestAirdrop(
        user.publicKey,
        2 * anchor.web3.LAMPORTS_PER_SOL
      );
      await provider.connection.confirmTransaction(sig);

      const ownerWoodAta = await ensureAta(user.publicKey, woodMint, user);

      await resourceManager.methods
        .mintResource(0, new anchor.BN(5))
        .accountsStrict({
          gameConfig: gameConfigPda,
          admin: admin.publicKey,
          resourceAuthority: resourceAuthorityPda,
          resourceMint: woodMint,
          ownerResourceAta: ownerWoodAta,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
        })
        .rpc();

      const acc = await getAccount(
        provider.connection,
        ownerWoodAta,
        undefined,
        TOKEN_2022_PROGRAM_ID
      );

      expect(Number(acc.amount)).to.equal(5);
    });

    it("burns resource from user's ATA", async () => {
      await ensureGameInitialized();

      const user = anchor.web3.Keypair.generate();
      const sig = await provider.connection.requestAirdrop(
        user.publicKey,
        2 * anchor.web3.LAMPORTS_PER_SOL
      );
      await provider.connection.confirmTransaction(sig);

      const ownerWoodAta = await ensureAta(user.publicKey, woodMint, user);

      await resourceManager.methods
        .mintResource(0, new anchor.BN(5))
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
        .burnResource(0, new anchor.BN(2))
        .accountsStrict({
          gameConfig: gameConfigPda,
          owner: user.publicKey,
          resourceMint: woodMint,
          ownerResourceAta: ownerWoodAta,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
        })
        .signers([user])
        .rpc();

      const acc = await getAccount(
        provider.connection,
        ownerWoodAta,
        undefined,
        TOKEN_2022_PROGRAM_ID
      );

      expect(Number(acc.amount)).to.equal(3);
    });

    it("fails to mint when resource type is invalid", async () => {
      await ensureGameInitialized();

      const user = anchor.web3.Keypair.generate();
      const sig = await provider.connection.requestAirdrop(
        user.publicKey,
        2 * anchor.web3.LAMPORTS_PER_SOL
      );
      await provider.connection.confirmTransaction(sig);

      const ownerWoodAta = await ensureAta(user.publicKey, woodMint, user);

      let failed = false;

      try {
        await resourceManager.methods
          .mintResource(6, new anchor.BN(1))
          .accountsStrict({
            gameConfig: gameConfigPda,
            admin: admin.publicKey,
            resourceAuthority: resourceAuthorityPda,
            resourceMint: woodMint,
            ownerResourceAta: ownerWoodAta,
            tokenProgram: TOKEN_2022_PROGRAM_ID,
          })
          .rpc();
      } catch (err: any) {
        failed = true;
        expect(err.toString()).to.contain("InvalidResourceType");
      }

      expect(failed).to.equal(true);
    });

    it("fails to mint when resource mint does not match selected type", async () => {
      await ensureGameInitialized();

      const user = anchor.web3.Keypair.generate();
      const sig = await provider.connection.requestAirdrop(
        user.publicKey,
        2 * anchor.web3.LAMPORTS_PER_SOL
      );
      await provider.connection.confirmTransaction(sig);

      const wrongAta = await ensureAta(user.publicKey, ironMint, user);

      let failed = false;

      try {
        await resourceManager.methods
          .mintResource(0, new anchor.BN(1)) // says WOOD
          .accountsStrict({
            gameConfig: gameConfigPda,
            admin: admin.publicKey,
            resourceAuthority: resourceAuthorityPda,
            resourceMint: ironMint, // but passes IRON mint
            ownerResourceAta: wrongAta,
            tokenProgram: TOKEN_2022_PROGRAM_ID,
          })
          .rpc();
      } catch (err: any) {
        failed = true;
        expect(err.toString()).to.contain("InvalidResourceMint");
      }

      expect(failed).to.equal(true);
    });

    it("fails to mint when amount is zero", async () => {
      await ensureGameInitialized();

      const user = anchor.web3.Keypair.generate();
      const sig = await provider.connection.requestAirdrop(
        user.publicKey,
        2 * anchor.web3.LAMPORTS_PER_SOL
      );
      await provider.connection.confirmTransaction(sig);

      const ownerWoodAta = await ensureAta(user.publicKey, woodMint, user);

      let failed = false;

      try {
        await resourceManager.methods
          .mintResource(0, new anchor.BN(0))
          .accountsStrict({
            gameConfig: gameConfigPda,
            admin: admin.publicKey,
            resourceAuthority: resourceAuthorityPda,
            resourceMint: woodMint,
            ownerResourceAta: ownerWoodAta,
            tokenProgram: TOKEN_2022_PROGRAM_ID,
          })
          .rpc();
      } catch (err: any) {
        failed = true;
        expect(err.toString()).to.contain("InvalidAmount");
      }

      expect(failed).to.equal(true);
    });

    it("fails when non-admin tries to mint resource", async () => {
      await ensureGameInitialized();

      const fakeAdmin = anchor.web3.Keypair.generate();
      const user = anchor.web3.Keypair.generate();

      let sig = await provider.connection.requestAirdrop(
        fakeAdmin.publicKey,
        2 * anchor.web3.LAMPORTS_PER_SOL
      );
      await provider.connection.confirmTransaction(sig);

      sig = await provider.connection.requestAirdrop(
        user.publicKey,
        2 * anchor.web3.LAMPORTS_PER_SOL
      );
      await provider.connection.confirmTransaction(sig);

      const ownerWoodAta = await ensureAta(user.publicKey, woodMint, user);

      let failed = false;

      try {
        await resourceManager.methods
          .mintResource(0, new anchor.BN(1))
          .accountsStrict({
            gameConfig: gameConfigPda,
            admin: fakeAdmin.publicKey, // wrong admin
            resourceAuthority: resourceAuthorityPda,
            resourceMint: woodMint,
            ownerResourceAta: ownerWoodAta,
            tokenProgram: TOKEN_2022_PROGRAM_ID,
          })
          .signers([fakeAdmin])
          .rpc();
      } catch {
        failed = true;
      }

      expect(failed).to.equal(true);
    });
  });
}