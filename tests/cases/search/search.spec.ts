import * as anchor from "@coral-xyz/anchor";
import { expect } from "chai";
import {
  TOKEN_2022_PROGRAM_ID,
  ASSOCIATED_TOKEN_PROGRAM_ID,
  createAssociatedTokenAccountInstruction,
  getAccount,
  getAssociatedTokenAddressSync,
} from "@solana/spl-token";

export function runSearchTests() {
  describe("search program", () => {
    const provider = anchor.AnchorProvider.env();
    anchor.setProvider(provider);
    const search = anchor.workspace.search as any;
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
    const [searchAuthorityPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("search_authority")],
      search.programId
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
    it("initializes player", async () => {
      const user = anchor.web3.Keypair.generate();

      const sig = await provider.connection.requestAirdrop(
        user.publicKey,
        2 * anchor.web3.LAMPORTS_PER_SOL
      );
      await provider.connection.confirmTransaction(sig);

      const [playerPda] = anchor.web3.PublicKey.findProgramAddressSync(
        [Buffer.from("player"), user.publicKey.toBuffer()],
        search.programId
      );

      await search.methods
        .initializePlayer()
        .accountsStrict({
          player: playerPda,
          owner: user.publicKey,
          systemProgram: anchor.web3.SystemProgram.programId,
        })
        .signers([user])
        .rpc();

      const player = await search.account.player.fetch(playerPda);

      expect(player.owner.toBase58()).to.equal(user.publicKey.toBase58());
      expect(player.lastSearchTimestamp.toNumber()).to.equal(0);
      expect(player.lastRolls[0]).to.equal(0);
      expect(player.lastRolls[1]).to.equal(0);
      expect(player.lastRolls[2]).to.equal(0);
      expect(player.pendingRewards).to.equal(false);
      expect(player.claimMask).to.equal(0);
    });

    it("performs search and sets pending rewards with full claim mask", async () => {
      await ensureGameInitialized();
      const user = anchor.web3.Keypair.generate();
      const sig = await provider.connection.requestAirdrop(
        user.publicKey,
        2 * anchor.web3.LAMPORTS_PER_SOL
      );
      await provider.connection.confirmTransaction(sig);

      const [playerPda] = anchor.web3.PublicKey.findProgramAddressSync(
        [Buffer.from("player"), user.publicKey.toBuffer()],
        search.programId
      );

      await search.methods
        .initializePlayer()
        .accountsStrict({
          player: playerPda,
          owner: user.publicKey,
          systemProgram: anchor.web3.SystemProgram.programId,
        })
        .signers([user])
        .rpc();

      await search.methods
        .searchResources()
        .accountsStrict({
          player: playerPda,
          owner: user.publicKey,
        })
        .signers([user])
        .rpc();

      const player = await search.account.player.fetch(playerPda);
      expect(player.lastSearchTimestamp.toNumber()).to.be.greaterThan(0);
      expect(player.lastRolls[0]).to.be.at.least(0);
      expect(player.lastRolls[0]).to.be.at.most(5);
      expect(player.lastRolls[1]).to.be.at.least(0);
      expect(player.lastRolls[1]).to.be.at.most(5);
      expect(player.lastRolls[2]).to.be.at.least(0);
      expect(player.lastRolls[2]).to.be.at.most(5);
      expect(player.pendingRewards).to.equal(true);
      expect(player.claimMask).to.equal(7); // 0b111
    });

    it("claims all three rewards one by one and mints 3 resources total", async () => {
      await ensureGameInitialized();

      const user = anchor.web3.Keypair.generate();

      const sig = await provider.connection.requestAirdrop(
        user.publicKey,
        3 * anchor.web3.LAMPORTS_PER_SOL
      );
      await provider.connection.confirmTransaction(sig);
      const [playerPda] = anchor.web3.PublicKey.findProgramAddressSync(
        [Buffer.from("player"), user.publicKey.toBuffer()],
        search.programId
      );

      await search.methods
        .initializePlayer()
        .accountsStrict({
          player: playerPda,
          owner: user.publicKey,
          systemProgram: anchor.web3.SystemProgram.programId,
        })
        .signers([user])
        .rpc();

      const ownerWoodAta = await ensureAta(user.publicKey, woodMint, user);
      const ownerIronAta = await ensureAta(user.publicKey, ironMint, user);
      const ownerGoldAta = await ensureAta(user.publicKey, goldMint, user);
      const ownerLeatherAta = await ensureAta(user.publicKey, leatherMint, user);
      const ownerStoneAta = await ensureAta(user.publicKey, stoneMint, user);
      const ownerDiamondAta = await ensureAta(user.publicKey, diamondMint, user);

      await search.methods
        .searchResources()
        .accountsStrict({
          player: playerPda,
          owner: user.publicKey,
        })
        .signers([user])
        .rpc();

      let player = await search.account.player.fetch(playerPda);
      expect(player.pendingRewards).to.equal(true);
      expect(player.claimMask).to.equal(7);
      const mintMap: Record<number, anchor.web3.PublicKey> = {
        0: woodMint,
        1: ironMint,
        2: goldMint,
        3: leatherMint,
        4: stoneMint,
        5: diamondMint,
      };
      const ataMap: Record<number, anchor.web3.PublicKey> = {
        0: ownerWoodAta,
        1: ownerIronAta,
        2: ownerGoldAta,
        3: ownerLeatherAta,
        4: ownerStoneAta,
        5: ownerDiamondAta,
      };

      const rolls = [...player.lastRolls].map((x: number) => Number(x));
      for (let i = 0; i < 3; i++) {
        const roll = rolls[i];

        await search.methods
          .claimSearchReward(i)
          .accountsStrict({
            player: playerPda,
            owner: user.publicKey,
            searchAuthority: searchAuthorityPda,
            searchProgram: search.programId,
            gameConfig: gameConfigPda,
            resourceAuthority: resourceAuthorityPda,
            resourceManagerProgram: resourceManager.programId,
            resourceMint: mintMap[roll],
            ownerResourceAta: ataMap[roll],
            tokenProgram: TOKEN_2022_PROGRAM_ID,
          })
          .signers([user])
          .rpc();
      }

      player = await search.account.player.fetch(playerPda);
      expect(player.pendingRewards).to.equal(false);
      expect(player.claimMask).to.equal(0);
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
      const goldAcc = await getAccount(
        provider.connection,
        ownerGoldAta,
        undefined,
        TOKEN_2022_PROGRAM_ID
      );
      const leatherAcc = await getAccount(
        provider.connection,
        ownerLeatherAta,
        undefined,
        TOKEN_2022_PROGRAM_ID
      );
      const stoneAcc = await getAccount(
        provider.connection,
        ownerStoneAta,
        undefined,
        TOKEN_2022_PROGRAM_ID
      );
      const diamondAcc = await getAccount(
        provider.connection,
        ownerDiamondAta,
        undefined,
        TOKEN_2022_PROGRAM_ID
      );
      const totalMinted =
        Number(woodAcc.amount) +
        Number(ironAcc.amount) +
        Number(goldAcc.amount) +
        Number(leatherAcc.amount) +
        Number(stoneAcc.amount) +
        Number(diamondAcc.amount);

      expect(totalMinted).to.equal(3);
    });
    it("fails to claim when there are no pending rewards", async () => {
      await ensureGameInitialized();

      const user = anchor.web3.Keypair.generate();

      const sig = await provider.connection.requestAirdrop(
        user.publicKey,
        2 * anchor.web3.LAMPORTS_PER_SOL
      );
      await provider.connection.confirmTransaction(sig);

      const [playerPda] = anchor.web3.PublicKey.findProgramAddressSync(
        [Buffer.from("player"), user.publicKey.toBuffer()],
        search.programId
      );
      const ownerWoodAta = await ensureAta(user.publicKey, woodMint, user);
      await search.methods
        .initializePlayer()
        .accountsStrict({
          player: playerPda,
          owner: user.publicKey,
          systemProgram: anchor.web3.SystemProgram.programId,
        })
        .signers([user])
        .rpc();

      let failed = false;
      try {
        await search.methods
          .claimSearchReward(0)
          .accountsStrict({
            player: playerPda,
            owner: user.publicKey,
            searchAuthority: searchAuthorityPda,
            searchProgram: search.programId,
            gameConfig: gameConfigPda,
            resourceAuthority: resourceAuthorityPda,
            resourceManagerProgram: resourceManager.programId,
            resourceMint: woodMint,
            ownerResourceAta: ownerWoodAta,
            tokenProgram: TOKEN_2022_PROGRAM_ID,
          })
          .signers([user])
          .rpc();
      } catch (err: any) {
        failed = true;
        expect(err.toString()).to.contain("NoPendingRewards");
      }
      expect(failed).to.equal(true);
    });

    it("fails to claim the same reward index twice", async () => {
      await ensureGameInitialized();
      const user = anchor.web3.Keypair.generate();
      const sig = await provider.connection.requestAirdrop(
        user.publicKey,
        3 * anchor.web3.LAMPORTS_PER_SOL
      );
      await provider.connection.confirmTransaction(sig);
      const [playerPda] = anchor.web3.PublicKey.findProgramAddressSync(
        [Buffer.from("player"), user.publicKey.toBuffer()],
        search.programId
      );
      const ownerWoodAta = await ensureAta(user.publicKey, woodMint, user);
      const ownerIronAta = await ensureAta(user.publicKey, ironMint, user);
      const ownerGoldAta = await ensureAta(user.publicKey, goldMint, user);
      const ownerLeatherAta = await ensureAta(user.publicKey, leatherMint, user);
      const ownerStoneAta = await ensureAta(user.publicKey, stoneMint, user);
      const ownerDiamondAta = await ensureAta(user.publicKey, diamondMint, user);
      await search.methods
        .initializePlayer()
        .accountsStrict({
          player: playerPda,
          owner: user.publicKey,
          systemProgram: anchor.web3.SystemProgram.programId,
        })
        .signers([user])
        .rpc();

      await search.methods
        .searchResources()
        .accountsStrict({
          player: playerPda,
          owner: user.publicKey,
        })
        .signers([user])
        .rpc();

      const player = await search.account.player.fetch(playerPda);
      const roll0 = Number(player.lastRolls[0]);
      const mintMap: Record<number, anchor.web3.PublicKey> = {
        0: woodMint,
        1: ironMint,
        2: goldMint,
        3: leatherMint,
        4: stoneMint,
        5: diamondMint,
      };
      const ataMap: Record<number, anchor.web3.PublicKey> = {
        0: ownerWoodAta,
        1: ownerIronAta,
        2: ownerGoldAta,
        3: ownerLeatherAta,
        4: ownerStoneAta,
        5: ownerDiamondAta,
      };
      await search.methods
        .claimSearchReward(0)
        .accountsStrict({
          player: playerPda,
          owner: user.publicKey,
          searchAuthority: searchAuthorityPda,
          searchProgram: search.programId,
          gameConfig: gameConfigPda,
          resourceAuthority: resourceAuthorityPda,
          resourceManagerProgram: resourceManager.programId,
          resourceMint: mintMap[roll0],
          ownerResourceAta: ataMap[roll0],
          tokenProgram: TOKEN_2022_PROGRAM_ID,
        })
        .signers([user])
        .rpc();

      let failed = false;
      try {
        await search.methods
          .claimSearchReward(0)
          .accountsStrict({
            player: playerPda,
            owner: user.publicKey,
            searchAuthority: searchAuthorityPda,
            searchProgram: search.programId,
            gameConfig: gameConfigPda,
            resourceAuthority: resourceAuthorityPda,
            resourceManagerProgram: resourceManager.programId,
            resourceMint: mintMap[roll0],
            ownerResourceAta: ataMap[roll0],
            tokenProgram: TOKEN_2022_PROGRAM_ID,
          })
          .signers([user])
          .rpc();
      } catch (err: any) {
        failed = true;
        expect(err.toString()).to.contain("RewardAlreadyClaimed");
      }
      expect(failed).to.equal(true);
    });

    it("blocks repeated search before cooldown expires", async () => {
      const user = anchor.web3.Keypair.generate();

      const sig = await provider.connection.requestAirdrop(
        user.publicKey,
        2 * anchor.web3.LAMPORTS_PER_SOL
      );
      await provider.connection.confirmTransaction(sig);

      const [playerPda] = anchor.web3.PublicKey.findProgramAddressSync(
        [Buffer.from("player"), user.publicKey.toBuffer()],
        search.programId
      );
      await search.methods
        .initializePlayer()
        .accountsStrict({
          player: playerPda,
          owner: user.publicKey,
          systemProgram: anchor.web3.SystemProgram.programId,
        })
        .signers([user])
        .rpc();

      await search.methods
        .searchResources()
        .accountsStrict({
          player: playerPda,
          owner: user.publicKey,
        })
        .signers([user])
        .rpc();

      let failed = false;
      try {
        await search.methods
          .searchResources()
          .accountsStrict({
            player: playerPda,
            owner: user.publicKey,
          })
          .signers([user])
          .rpc();
      } catch {
        failed = true;
      }

      expect(failed).to.equal(true);
    });
    it("fails when wrong owner tries to use чужий player PDA", async () => {
      const owner = anchor.web3.Keypair.generate();
      const attacker = anchor.web3.Keypair.generate();

      let sig = await provider.connection.requestAirdrop(
        owner.publicKey,
        2 * anchor.web3.LAMPORTS_PER_SOL
      );
      await provider.connection.confirmTransaction(sig);

      sig = await provider.connection.requestAirdrop(
        attacker.publicKey,
        2 * anchor.web3.LAMPORTS_PER_SOL
      );
      await provider.connection.confirmTransaction(sig);

      const [playerPda] = anchor.web3.PublicKey.findProgramAddressSync(
        [Buffer.from("player"), owner.publicKey.toBuffer()],
        search.programId
      );
      await search.methods
        .initializePlayer()
        .accountsStrict({
          player: playerPda,
          owner: owner.publicKey,
          systemProgram: anchor.web3.SystemProgram.programId,
        })
        .signers([owner])
        .rpc();

      let failed = false;
      try {
        await search.methods
          .searchResources()
          .accountsStrict({
            player: playerPda,
            owner: attacker.publicKey,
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