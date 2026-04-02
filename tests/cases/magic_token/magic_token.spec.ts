import * as anchor from "@coral-xyz/anchor";
import { expect } from "chai";
import {
  TOKEN_2022_PROGRAM_ID,
  ASSOCIATED_TOKEN_PROGRAM_ID,
  createAssociatedTokenAccountInstruction,
  getAssociatedTokenAddressSync,
} from "@solana/spl-token";

export function runMagicTokenTests() {
  describe("magic_token program", () => {
    const provider = anchor.AnchorProvider.env();
    anchor.setProvider(provider);
    const magicToken = anchor.workspace.magicToken as any;
    const admin = provider.wallet;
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
    async function ensureAta(owner: anchor.web3.PublicKey) {
      const ata = getAssociatedTokenAddressSync(
        magicTokenMintPda,
        owner,
        false,
        TOKEN_2022_PROGRAM_ID,
        ASSOCIATED_TOKEN_PROGRAM_ID
      );
      try {
        await provider.connection.getTokenAccountBalance(ata);
      } catch {
        const tx = new anchor.web3.Transaction().add(
          createAssociatedTokenAccountInstruction(
            admin.publicKey,
            ata,
            owner,
            magicTokenMintPda,
            TOKEN_2022_PROGRAM_ID,
            ASSOCIATED_TOKEN_PROGRAM_ID
          )
        );
        await provider.sendAndConfirm(tx);
      }
      return ata;
    }

    it("fails when user tries to mint MagicToken directly", async () => {
  await ensureMagicTokenInitialized();

  const fakeUser = anchor.web3.Keypair.generate();
  const sig = await provider.connection.requestAirdrop(
    fakeUser.publicKey,
    2 * anchor.web3.LAMPORTS_PER_SOL
  );
  await provider.connection.confirmTransaction(sig);
  const userMagicAta = await ensureAta(fakeUser.publicKey);
  const wrongMarketplaceProgram = magicToken.programId;
  const [wrongMarketplaceAuthority] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("marketplace_authority")],
    wrongMarketplaceProgram
  );
  let failed = false;

  try {
    await magicToken.methods
      .mintMagicReward(new anchor.BN(100))
      .accountsStrict({
        magicTokenConfig: magicTokenConfigPda,
        marketplaceAuthority: wrongMarketplaceAuthority,
        marketplaceProgram: wrongMarketplaceProgram,
        magicTokenAuthority: magicTokenAuthorityPda,
        magicTokenMint: magicTokenMintPda,
        ownerMagicTokenAta: userMagicAta,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
      })
      .rpc();
  } catch (err: any) {
    failed = true;
    expect(err.toString()).to.contain("InvalidMarketplaceProgram");
  }
  expect(failed).to.equal(true);
});
  });
}