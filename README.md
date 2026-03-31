# Гра "Козацький бізнес" — Solana Devnet

## Program IDs (Devnet)

| Програма | Program ID |
|----------|-----------|
| resource_manager | `E7ppktEndTEYLvwPxDdSEqG3oZkHBojREJBR5CzBMwYE` |
| magic_token | `65MBABwZm3zeeH2MPa7HcfTwz4GQKVv86tVGmhSRU4cP` |
| search | `GdAymZG3xrSA27iZ2na52hbU29yBN2S6WX5jNhJMatp` |
| crafting | `HqQQCidFi2XjFZH2Xyq2Sx9KhoStNXtyW5yRcUbdJCUm` |
| item_nft | `EKW1TD3nneUrsX5DvVusJZVrmv85356xLdj4xDq6Njkp` |
| marketplace | `3fCginMwbAAdKyp3wxJgj2epxQexFrZr2fEJWVDrtYkF` |

---

## Архітектура програм

```
cossack_business/
├── programs/
│   ├── resource_manager/   # SPL Token-2022 ресурси (WOOD, IRON, GOLD, LEATHER, STONE, DIAMOND)
│   ├── search/             # Пошук ресурсів з он-чейн таймером 60с
│   ├── crafting/           # Крафт NFT-предметів зі спаленням ресурсів
│   ├── item_nft/           # Керування NFT-предметами
│   ├── marketplace/        # Продаж предметів за MagicToken
│   └── magic_token/        # Мінт MagicToken тільки через Marketplace CPI
├── tests/
│   └── cossack_business.ts # Тести всіх програм
└── Anchor.toml
```

### Структура акаунтів (PDA)

```rust
/// Глобальна конфігурація гри
pub struct GameConfig {
    pub admin: Pubkey,
    pub resource_mints: [Pubkey; 6],  // WOOD, IRON, GOLD, LEATHER, STONE, DIAMOND
    pub magic_token_mint: Pubkey,
    pub item_prices: [u64; 4],        // ціни предметів у MagicToken
    pub bump: u8,
}

/// Акаунт гравця з таймером пошуку
pub struct PlayerAccount {
    pub owner: Pubkey,
    pub last_search_timestamp: i64,   // он-чейн таймер (Unix timestamp)
    pub pending_resources: [u8; 3],   // результат останнього пошуку
    pub bump: u8,
}

/// Метадані предмета (NFT)
pub struct ItemMetadata {
    pub item_type: u8,   // 0=Шабля, 1=Посох, 2=Броня, 3=Браслет
    pub owner: Pubkey,
    pub mint: Pubkey,
    pub bump: u8,
}

/// Конфігурація MagicToken
pub struct MagicConfig {
    pub admin: Pubkey,
    pub mint: Pubkey,
    pub marketplace: Pubkey,  // тільки цей акаунт може мінтити
    pub bump: u8,
}
```

---

## Механіка безпеки

- **PDA authority** — всі мінти контролюються через PDA, прямий доступ заборонено
- **Таймер пошуку** — `last_search_timestamp` зберігається он-чейн, кулдаун 60 секунд
- **MagicToken** — мінтується виключно через CPI з Marketplace (`constraint = caller == config.marketplace`)
- **Підпис транзакцій** — всі операції потребують підпису власника

---

## Рецепти предметів

| Предмет | Рецепт |
|---------|--------|
| Шабля козака (0) | 3× Залізо + 1× Дерево + 1× Шкіра |
| Посох старійшини (1) | 2× Дерево + 1× Золото + 1× Алмаз |
| Броня характерника (2) | 4× Шкіра + 2× Залізо + 1× Золото |
| Бойовий браслет (3) | 4× Залізо + 2× Золото + 2× Алмаз |

---

## Встановлення

### Вимоги

```bash
rustc --version   # 1.94+
solana --version  # 3.x (Agave)
anchor --version  # 0.31.0
node --version    # 20+
```

### Клонування та встановлення залежностей

```bash
git clone <repo_url>
cd cossack_business
npm install
```

---

## Інструкції з деплою

### 1. Налаштування середовища

```bash
solana config set --url devnet
solana config set --keypair ~/.config/solana/id.json
# Отримати SOL: https://faucet.solana.com (потрібно ~9 SOL)
solana balance
```

### 2. Збірка та деплой

```bash
anchor build
anchor keys sync
anchor build

anchor deploy --program-name resource_manager
anchor deploy --program-name magic_token
anchor deploy --program-name search
anchor deploy --program-name crafting
anchor deploy --program-name item_nft
anchor deploy --program-name marketplace
```

---

## Запуск тестів

```bash
anchor test --skip-local-validator
```

### Результати тестів

```
Cossack Business
  ✔ Ініціалізує GameConfig (773ms)
  ✔ Реєструє гравця (872ms)
  ✔ Виконує пошук ресурсів (630ms)
  ✔ Блокує повторний пошук раніше 60 секунд (95ms)
  ✔ Крафтить предмет — Шабля козака (778ms)
  ✔ Продає предмет на Marketplace (870ms)
  ✔ Ініціалізує MagicToken конфіг (1297ms)

7 passing (5s)
```

---

## Приклади взаємодії

### Реєстрація гравця

```typescript
const [playerAccountPda] = PublicKey.findProgramAddressSync(
  [Buffer.from("player"), wallet.publicKey.toBuffer()],
  searchProgram.programId
);

await searchProgram.methods
  .registerPlayer()
  .accounts({
    playerAccount: playerAccountPda,
    player: wallet.publicKey,
    systemProgram: SystemProgram.programId,
  })
  .rpc();
```

### Пошук ресурсів (кулдаун 60с)

```typescript
await searchProgram.methods
  .searchResources()
  .accounts({
    playerAccount: playerAccountPda,
    player: wallet.publicKey,
  })
  .rpc();

const player = await searchProgram.account.playerAccount.fetch(playerAccountPda);
console.log("Знайдені ресурси:", player.pendingResources); // напр. [3, 0, 2]
```

### Крафт предмета

```typescript
const itemMint = Keypair.generate();
const [itemMetadataPda] = PublicKey.findProgramAddressSync(
  [Buffer.from("item_metadata"), itemMint.publicKey.toBuffer()],
  craftingProgram.programId
);

await craftingProgram.methods
  .craftItem(0) // 0 = Шабля козака
  .accounts({
    itemMetadata: itemMetadataPda,
    itemMint: itemMint.publicKey,
    player: wallet.publicKey,
    systemProgram: SystemProgram.programId,
  })
  .rpc();
```

---

## Технічний стек

| Інструмент | Версія |
|-----------|--------|
| Rust | 1.94.1 |
| Anchor Framework | 0.31.0 |
| Solana CLI (Agave) | 3.1.12 |
| Node.js | 20.x |
| @coral-xyz/anchor | 0.31.0 |

Мережа: **Solana Devnet** — https://explorer.solana.com/?cluster=devnet
