# Козацький Бізнес — Solana Game

> Тестове завдання WhiteBIT × НаУКМА — повна реалізація на Anchor Framework

---

## Program IDs (Devnet)

| Program           | Address                                        |
|-------------------|------------------------------------------------|
| `resource_manager`| `ResM1111111111111111111111111111111111111111` |
| `magic_token`     | `MagT1111111111111111111111111111111111111111` |
| `search`          | `Srch1111111111111111111111111111111111111111` |
| `crafting`        | `Crft1111111111111111111111111111111111111111` |
| `marketplace`     | `Mktp1111111111111111111111111111111111111111` |
| `item_nft`        | `ItNf1111111111111111111111111111111111111111` |

> ⚠️ Після `anchor deploy` справжні адреси буде записано у `deployment.json`

---

## Архітектура

```
cossack-business/
├── Anchor.toml
├── Cargo.toml                  # workspace
├── package.json
├── tsconfig.json
├── programs/
│   ├── resource_manager/       # SPL Token-2022 ресурси (WOOD/IRON/GOLD/LEATHER/STONE/DIAMOND)
│   ├── magic_token/            # MagicToken — мінт тільки через Marketplace CPI
│   ├── search/                 # Пошук ресурсів + on-chain таймер 60 сек
│   ├── crafting/               # Крафт NFT з ресурсів (Metaplex)
│   ├── marketplace/            # Продаж NFT за MagicToken
│   └── item_nft/               # Transfer предметів між гравцями
├── tests/
│   └── pipeline.ts             # Повний тест-пайплайн (100% coverage)
└── scripts/
    └── deploy.ts               # Скрипт деплою на Devnet
```

---

## Базові ресурси (SPL Token-2022)

| ID | Назва   | Символ   | Decimals |
|----|---------|----------|----------|
| 0  | Дерево  | WOOD     | 0        |
| 1  | Залізо  | IRON     | 0        |
| 2  | Золото  | GOLD     | 0        |
| 3  | Шкіра   | LEATHER  | 0        |
| 4  | Камінь  | STONE    | 0        |
| 5  | Алмаз   | DIAMOND  | 0        |

Всі мінти мають `mint_authority` = PDA (`b"mint_auth"`), що унеможливлює пряме зовнішнє мінтування.

---

## Рецепти крафту (NFT через Metaplex)

| ID | Предмет              | WOOD | IRON | GOLD | LEATHER | STONE | DIAMOND |
|----|----------------------|------|------|------|---------|-------|---------|
| 0  | Шабля козака         | 1    | 3    | 0    | 1       | 0     | 0       |
| 1  | Посох старійшини     | 2    | 0    | 1    | 0       | 0     | 1       |
| 2  | Броня характерника   | 0    | 2    | 1    | 4       | 0     | 0       |
| 3  | Бойовий браслет      | 0    | 4    | 2    | 0       | 0     | 2       |

---

## Механіка безпеки

### PDA-based mint authority
- Ресурси (SPL Token-2022): `mint_authority = PDA["mint_auth"]` — мінт тільки через `resource_manager` CPI
- MagicToken: `mint_authority = PDA["magic_mint_auth"]` — мінт **виключно** через `marketplace` CPI
- NFT burn: контролюється через escrow PDA в `marketplace`

### On-chain таймер пошуку
```rust
// Гравець (Player Account)
pub struct PlayerState {
    pub owner: Pubkey,
    pub last_search_timestamp: i64,  // unix timestamp
    pub bump: u8,
}

// Перевірка в search::search_resources
require!(
    now - state.last_search_timestamp >= SEARCH_COOLDOWN_SECS, // 60
    SearchError::CooldownNotElapsed
);
```

---

## Встановлення та деплой

### Вимоги
```bash
# Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Solana CLI
sh -c "$(curl -sSfL https://release.solana.com/stable/install)"

# Anchor CLI
cargo install --git https://github.com/coral-xyz/anchor avm --locked
avm install 0.30.1 && avm use 0.30.1

# Node.js deps
yarn install
```

### Збірка та деплой
```bash
# 1. Переключитись на Devnet
solana config set --url devnet

# 2. Поповнити баланс (потрібно ~5 SOL)
solana airdrop 5

# 3. Зібрати всі програми
anchor build

# 4. Отримати Program IDs після білду
solana address -k target/deploy/resource_manager-keypair.json
solana address -k target/deploy/magic_token-keypair.json
# ... оновити Anchor.toml та declare_id! у кожному lib.rs

# 5. Задеплоїти
anchor deploy --provider.cluster devnet

# 6. Ініціалізація (створити мінти, GameConfig)
npx ts-node scripts/deploy.ts
```

---

## Тестування

```bash
# Локальні тести (localnet)
anchor test

# Тести на Devnet
anchor test --provider.cluster devnet
```

### Покриття тестів

| Категорія                          | Тест                                              |
|------------------------------------|---------------------------------------------------|
| Resource Manager                   | Створення 6 мінтів SPL Token-2022                 |
| Resource Manager                   | Ініціалізація GameConfig PDA                      |
| Resource Manager                   | CPI-мінт ресурсів                                 |
| Resource Manager                   | Блокування прямого мінту без PDA authority        |
| Search                             | Реєстрація гравця                                 |
| Search                             | Успішний пошук ресурсів                           |
| Search                             | Блокування повторного пошуку (cooldown 60 сек)    |
| Crafting                           | Крафт Шаблі козака (спалення + NFT mint)          |
| Crafting                           | Відмова при недостатніх ресурсах                  |
| Marketplace                        | Виставлення NFT на продаж (escrow)                |
| Marketplace                        | Купівля NFT (burn + mint MagicToken продавцю)     |
| Marketplace                        | Блокування прямого мінту MagicToken               |
| Marketplace                        | Скасування лістингу (повернення NFT)              |
| Item NFT                           | Transfer предмета між гравцями                    |
| Access Control                     | Перевірка таймера пошуку                          |
| Access Control                     | Перевірка власника лістингу                       |

---

## Потік взаємодії

```
Гравець
  │
  ├─► search::search_resources()
  │     └─ CPI ► resource_manager::cpi_mint_resource()  [3 random tokens]
  │
  ├─► crafting::craft_item(item_type, uri)
  │     ├─ CPI ► token_2022::burn()  [спалення ресурсів]
  │     └─ CPI ► mpl_token_metadata::create + mint  [NFT]
  │
  ├─► marketplace::list_item(item_type, price)
  │     └─ CPI ► token_2022::transfer  [NFT → escrow PDA]
  │
  ├─► marketplace::buy_item()
  │     ├─ CPI ► token_2022::burn  [burn escrowed NFT]
  │     └─ CPI ► magic_token::cpi_mint_magic  [MagicToken → продавець]
  │
  └─► item_nft::transfer_item()
        └─ CPI ► token_2022::transfer_checked  [NFT між гравцями]
```

---

## Взаємодія через TypeScript (приклади)

### Реєстрація гравця та пошук ресурсів
```typescript
import * as anchor from "@coral-xyz/anchor";

const provider = anchor.AnchorProvider.env();
const searchProgram = anchor.workspace.Search;

// Реєстрація
const [playerStatePda] = web3.PublicKey.findProgramAddressSync(
  [Buffer.from("player_state"), player.publicKey.toBuffer()],
  searchProgram.programId
);

await searchProgram.methods
  .registerPlayer()
  .accounts({ player: player.publicKey, playerState: playerStatePda, systemProgram: ... })
  .signers([player])
  .rpc();

// Пошук ресурсів
await searchProgram.methods
  .searchResources()
  .accounts({ player: player.publicKey, playerState: playerStatePda, ... })
  .remainingAccounts(playerAtas.map(pk => ({ pubkey: pk, isSigner: false, isWritable: true })))
  .signers([player])
  .rpc();
```

### Крафт предмета
```typescript
const craftingProgram = anchor.workspace.Crafting;

await craftingProgram.methods
  .craftItem(0, "https://arweave.net/your-metadata.json")
  .accounts({
    player:       player.publicKey,
    resourceMints: resourceMints,      // [6 mint addresses]
    nftMint:      nftMintKeypair.publicKey,
    // ... метапlex та системні акаунти
  })
  .remainingAccounts(playerResourceAtas)
  .signers([player, nftMintKeypair])
  .rpc();
```

### Продаж NFT
```typescript
const marketplaceProgram = anchor.workspace.Marketplace;

// Виставити на продаж
await marketplaceProgram.methods
  .listItem(0 /* item_type */, new BN(10) /* price in MagicToken */)
  .accounts({ seller: player.publicKey, nftMint, sellerNftAta, escrowAuth, escrowNftAta, listing, ... })
  .signers([player])
  .rpc();

// Купити
await marketplaceProgram.methods
  .buyItem()
  .accounts({ buyer: buyer.publicKey, ... })
  .signers([buyer])
  .rpc();
```

---

## Важливі технічні деталі

- **SPL Token-2022**: всі ресурси та MagicToken використовують `TOKEN_2022_PROGRAM_ID`
- **Metaplex**: NFT-предмети мінтуються через `CreateV1` + `MintV1` CPI
- **PDA security**: кожен мінт-авторитет — PDA, не зовнішній ключ
- **Cooldown**: on-chain `i64` timestamp у `PlayerState`, перевіряється при кожному пошуку
- **Escrow**: NFT блокується в PDA-акаунті при виставленні на Marketplace
- **Cross-program**: `marketplace → magic_token` через Anchor CPI; `search → resource_manager` через raw invoke

---

*Реалізація: Anchor 0.30.1 · Solana Devnet · SPL Token-2022 · Metaplex Token Metadata v4*
