import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { PublicKey, Keypair, SystemProgram } from "@solana/web3.js";
import {
  TOKEN_2022_PROGRAM_ID,
  createMint,
  getOrCreateAssociatedTokenAccount,
  mintTo,
  getAccount,
} from "@solana/spl-token";
import { assert } from "chai";

describe("Cossack Business", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const wallet = provider.wallet as anchor.Wallet;
  
  // Завантажуємо всі програми
  const resourceManager = anchor.workspace.ResourceManager;
  const searchProgram = anchor.workspace.Search;
  const craftingProgram = anchor.workspace.Crafting;
  const marketplaceProgram = anchor.workspace.Marketplace;
  const magicTokenProgram = anchor.workspace.MagicToken;

  let gameConfigPda: PublicKey;
  let playerAccountPda: PublicKey;
  let resourceMints: Keypair[] = [];

  before(async () => {
    // Деривуємо PDA адреси
    [gameConfigPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("game_config")],
      resourceManager.programId
    );

    [playerAccountPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("player"), wallet.publicKey.toBuffer()],
      searchProgram.programId
    );
  });

  // resource_manager тести

  it("Ініціалізує GameConfig", async () => {
    const tx = await resourceManager.methods
      .initialize()
      .accounts({
        gameConfig: gameConfigPda,
        admin: wallet.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const config = await resourceManager.account.gameConfig.fetch(gameConfigPda);
    assert.ok(config.admin.equals(wallet.publicKey));
    console.log("✅ GameConfig ініціалізовано:", tx);
  });

  // search тести 

  it("Реєструє гравця", async () => {
    await searchProgram.methods
      .registerPlayer()
      .accounts({
        playerAccount: playerAccountPda,
        player: wallet.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const player = await searchProgram.account.playerAccount.fetch(playerAccountPda);
    assert.ok(player.owner.equals(wallet.publicKey));
    assert.equal(player.lastSearchTimestamp.toNumber(), 0);
    console.log("✅ Гравець зареєстрований");
  });

  it("Виконує пошук ресурсів", async () => {
    await searchProgram.methods
      .searchResources()
      .accounts({
        playerAccount: playerAccountPda,
        player: wallet.publicKey,
      })
      .rpc();

    const player = await searchProgram.account.playerAccount.fetch(playerAccountPda);
    assert.isAbove(player.lastSearchTimestamp.toNumber(), 0);
    console.log("✅ Пошук виконано. Ресурси:", player.pendingResources);
  });

  it("Блокує повторний пошук раніше 60 секунд", async () => {
    try {
      await searchProgram.methods
        .searchResources()
        .accounts({
          playerAccount: playerAccountPda,
          player: wallet.publicKey,
        })
        .rpc();
      assert.fail("Мало б бути помилку кулдауну");
    } catch (err) {
      assert.include(err.toString(), "SearchOnCooldown");
      console.log("✅ Кулдаун перевірено правильно");
    }
  });

  // crafting тести

  it("Крафтить предмет (Шабля козака)", async () => {
    const itemMint = Keypair.generate();
    
    const [itemMetadataPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("item_metadata"), itemMint.publicKey.toBuffer()],
      craftingProgram.programId
    );

    await craftingProgram.methods
      .craftItem(0) // item_type = 0 (Шабля)
      .accounts({
        itemMetadata: itemMetadataPda,
        itemMint: itemMint.publicKey,
        player: wallet.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const metadata = await craftingProgram.account.itemMetadata.fetch(itemMetadataPda);
    assert.equal(metadata.itemType, 0);
    assert.ok(metadata.owner.equals(wallet.publicKey));
    console.log("✅ Шабля козака скрафчена");
  });

  // marketplace тести 

  it("Продає предмет на Marketplace", async () => {
    const tx = await marketplaceProgram.methods
      .sellItem(0) // item_type = 0
      .accounts({
        seller: wallet.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    console.log("✅ Предмет продано, tx:", tx);
  });

  // magic_token тести

  it("Ініціалізує MagicToken конфіг", async () => {
    const magicMint = Keypair.generate();
    
    const [magicConfigPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("magic_config")],
      magicTokenProgram.programId
    );

    // Створюємо мінт для MagicToken
    await createMint(
      provider.connection,
      wallet.payer,
      magicConfigPda, // authority = PDA
      null,
      0,
      magicMint,
      { commitment: "confirmed" },
      TOKEN_2022_PROGRAM_ID
    );

    await magicTokenProgram.methods
      .initialize()
      .accounts({
        magicConfig: magicConfigPda,
        magicMint: magicMint.publicKey,
        admin: wallet.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const config = await magicTokenProgram.account.magicConfig.fetch(magicConfigPda);
    assert.ok(config.admin.equals(wallet.publicKey));
    console.log("✅ MagicToken конфіг ініціалізовано");
  });
});