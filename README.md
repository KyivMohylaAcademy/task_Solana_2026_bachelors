# Гра «Козацький бізнес» для Solana

Реалізація тестового завдання WhiteBIT для екосистеми Solana на базі `Anchor Framework 0.32.1`.

Проєкт моделює просту on-chain гру з шістьма окремими програмами:

- `resource_manager`
- `magic_token`
- `search`
- `item_nft`
- `crafting`
- `marketplace`

У грі є базові ресурси на `SPL Token-2022`, крафт NFT-предметів, маркетплейс із продажем предметів за `MagicToken`, а також ончейн-кулдаун на пошук ресурсів.

## Відповідність вимогам завдання

У межах цього репозиторію виконано всі ключові вимоги з [TASK.md](TASK.md), що стосуються коду, тестів і деплою:

- реалізовано 6 окремих Solana-програм на `Rust + Anchor`
- використано `Anchor 0.32.1` як актуальний stable toolchain
- базові ресурси реалізовано як `SPL Token-2022` mint-акаунти з `decimals = 0`
- крафт предметів реалізовано через окрему програму `crafting`
- NFT-предмети реалізовано через окрему програму `item_nft`
- продаж предметів за `MagicToken` реалізовано через окрему програму `marketplace`
- `MagicToken` мінтиться лише через `marketplace`
- пошук ресурсів реалізовано з ончейн-кулдауном через PDA-акаунт гравця
- критичні сценарії захищені перевірками PDA, signer checks та міжпрограмними обмеженнями
- локальні інтеграційні тести проходять як через `npm test`, так і через `anchor`-сценарій
- усі 6 програм задеплоєні на `Solana Devnet`
- Rust-код документовано у форматі `///`

## Короткий огляд реалізації

Гра працює за таким циклом:

1. Адміністратор ініціалізує конфігурацію гри, створює 6 ресурсних mint-акаунтів і mint для `MagicToken`.
2. Гравець реєструється в програмі `search`.
3. Гравець виконує пошук і отримує рівно 3 псевдовипадкові ресурси.
4. Коли ресурсів достатньо, гравець крафтить NFT-предмет.
5. Гравець може виставити NFT на маркетплейс.
6. Під час купівлі лістинг закривається, NFT спалюється, а продавець отримує `MagicToken` у розмірі ціни предмета.

## Архітектура програм

| Програма | Основні інструкції | Призначення |
|---|---|---|
| `resource_manager` | `initialize_game`, `create_resource_mint`, `set_magic_token_mint`, `mint_resource`, `burn_resource` | Зберігає глобальну конфігурацію гри, створює mint-акаунти ресурсів, виконує контрольований mint і burn ресурсів |
| `magic_token` | `initialize_magic_token`, `mint_magic_token` | Створює mint `MagicToken` і дозволяє mint лише авторизованому CPI із `marketplace` |
| `search` | `register_player`, `search_resources` | Реєструє гравця, відстежує кулдаун і виконує пошук ресурсів |
| `item_nft` | `mint_item`, `burn_item` | Створює NFT-предмети, записує `ItemMetadata`, у production-режимі створює Metaplex metadata і master edition |
| `crafting` | `craft_item` | Перевіряє рецепт, спалює ресурси через CPI в `resource_manager`, мінтить NFT через CPI в `item_nft` |
| `marketplace` | `list_item`, `delist_item`, `buy_item` | Переміщує NFT в escrow, дозволяє делістинг продавцю, завершує продаж через burn NFT і mint `MagicToken` |

## Базові ресурси

У грі визначено 6 базових ресурсів. Усі вони створюються як `Token-2022` mint-акаунти з `decimals = 0`.

| ID | Назва | Символ | Decimals |
|---|---|---|---|
| 0 | Дерево | `WOOD` | `0` |
| 1 | Залізо | `IRON` | `0` |
| 2 | Золото | `GOLD` | `0` |
| 3 | Шкіра | `LEATHER` | `0` |
| 4 | Камінь | `STONE` | `0` |
| 5 | Алмаз | `DIAMOND` | `0` |

## Предмети, рецепти та ціни

У коді підтримується 4 типи NFT-предметів.

| Тип | Назва | Рецепт | Ціна в `MagicToken` |
|---|---|---|---|
| 0 | Шабля козака | `1 x Дерево + 3 x Залізо + 1 x Шкіра` | `10` |
| 1 | Посох старійшини | `2 x Дерево + 1 x Золото + 1 x Алмаз` | `15` |
| 2 | Броня характерника | `2 x Залізо + 1 x Золото + 4 x Шкіра` | `20` |
| 3 | Бойовий браслет | `4 x Залізо + 2 x Золото + 2 x Алмаз` | `25` |

Рецепти зашиті в [recipes.rs](/e:/Education/Основи%20блокчейн%20та%20криптовалют/task_Solana_Molchanov/programs/crafting/src/recipes.rs), а ціни зберігаються в `GameConfig.item_prices`.

## Ончейн-стан і PDA

### Основні state-акаунти

- `GameConfig` зберігає адміністратора, адреси ресурсних mint-акаунтів, mint `MagicToken`, ціни предметів і bump.
- `Player` зберігає власника, час останнього пошуку і bump.
- `ItemMetadata` зберігає тип предмета, власника на момент створення, mint NFT і bump.
- `Listing` зберігає продавця, mint NFT, тип предмета, ціну і bump лістингу.

### Основні PDA

| Призначення | Seed |
|---|---|
| `GameConfig` | `["game_config"]` |
| `resource_manager::mint_authority` | `["mint_authority"]` |
| `resource_mint` | `["resource_mint", resource_id]` |
| `magic_mint` | `["magic_mint"]` |
| `magic_authority` | `["magic_authority"]` |
| `Player` | `["player", owner]` |
| `search_authority` | `["search_authority"]` |
| `crafting_authority` | `["crafting_authority"]` |
| `nft_authority` | `["nft_authority"]` |
| `ItemMetadata` | `["item", nft_mint]` |
| `Listing` | `["listing", nft_mint]` |
| `marketplace_authority` | `["marketplace_authority"]` |

## Реалізовані правила доступу

- ресурси не можна напряму мінтити через `Token-2022`; mint ресурсів проходить лише через `search -> resource_manager`
- ресурси не можна напряму спалювати; burn ресурсів проходить лише через `crafting -> resource_manager`
- NFT не можна напряму мінтити; mint NFT проходить лише через `crafting -> item_nft`
- NFT не можна напряму спалювати; burn NFT проходить лише через `marketplace -> item_nft`
- `MagicToken` не можна напряму мінтити; mint проходить лише через `marketplace -> magic_token`
- перевірка права виклику побудована на PDA-authority, `is_signer`, `has_one`, `seeds` і порівнянні очікуваних зовнішніх програм

## Механіка пошуку

Пошук реалізовано в програмі `search`.

- гравець реєструється в PDA-акаунті `Player`
- кулдаун зберігається ончейн у `Player.last_search_timestamp`
- у production-режимі кулдаун становить `60` секунд
- у тестовому режимі через feature `testing` кулдаун скорочено до `2` секунд
- кожен успішний пошук видає рівно `3` ресурси
- вибір ресурсів є псевдовипадковим і базується на `slot`, `unix_timestamp`, адресі гравця та попередньому timestamp пошуку

## Механіка крафту

Крафт реалізовано в програмі `crafting`.

Під час виклику `craft_item`:

1. перевіряється тип предмета і відповідний рецепт
2. перевіряється наявність потрібної кількості ресурсів у гравця
3. ресурси спалюються через CPI у `resource_manager`
4. мінтиться NFT через CPI у `item_nft`
5. створюється `ItemMetadata`

У production-режимі `item_nft` також створює Metaplex `metadata` і `master edition`.

## Механіка маркетплейсу

Маркетплейс реалізовано в програмі `marketplace`.

### `list_item`

- створює PDA `Listing`
- переміщує NFT продавця в escrow-акаунт маркетплейсу
- ціна береться з `GameConfig.item_prices` відповідно до типу предмета

### `delist_item`

- доступний лише продавцю
- повертає NFT з escrow назад продавцю
- закриває PDA `Listing`

### `buy_item`

У поточній реалізації продаж завершується так:

1. NFT в escrow спалюється через CPI в `item_nft`
2. продавцю мінтиться `MagicToken` у розмірі `listing.price`
3. escrow-акаунт закривається
4. лістинг видаляється

Тобто фінальний стан продажу в цьому проєкті такий: предмет зникає з обігу, а продавець отримує винагороду в `MagicToken`.

## Toolchain

Проєкт зібраний і перевірений у такому стеку:

- `Anchor CLI 0.32.1`
- `anchor-lang 0.32.1`
- `@coral-xyz/anchor 0.32.1`
- `Solana toolchain 2.1.6`
- `Rust`
- `TypeScript`
- `PowerShell + WSL2`

## Локальні передумови

### Windows / PowerShell

- `Node.js`
- `npm`
- `Rust`
- `PowerShell`

### WSL2

- Ubuntu або сумісний дистрибутив
- `solana` і `solana-test-validator` у `PATH`
- `anchor` у `PATH`
- системні пакети `pkg-config`, `libudev-dev`, `libssl-dev`, `build-essential`

У репозиторії використано PowerShell-обгортки, які запускають build, test і deploy через WSL у тимчасовій ASCII-папці. Це потрібно для стабільної роботи з Windows-шляхами, які містять пробіли або кирилицю.

## Встановлення залежностей

```powershell
npm install
```

## Збірка

Рекомендований спосіб:

```powershell
npm run build
```

Еквівалент:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\build-local.ps1
```

## Локальний запуск тестів

Повний прогін усіх тестів:

```powershell
npm test
```

Повний прогін через `anchor`-сценарій:

```powershell
npm run test:anchor
```

Запуск конкретного suite:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\run-tests-wsl.ps1 -TestFiles tests/2_search.ts
```

Остання локальна перевірка перед деплоєм:

- `npm test`: `21 passing`
- `npm run test:anchor`: `21 passing`

## Покриття тестами

Інтеграційні TypeScript-тести закривають обов’язкові сценарії із завдання.

| Файл | Що перевіряє |
|---|---|
| `tests/1_initialize.ts` | ініціалізацію гри, створення 6 ресурсних mint-акаунтів, ініціалізацію `MagicToken`, реєстрацію гравця |
| `tests/2_search.ts` | валідність `remaining_accounts`, заборону прямого mint ресурсів, успішний пошук, кулдаун і повторний пошук |
| `tests/3_crafting.ts` | заборону прямого burn ресурсів, заборону прямого mint NFT, успішний крафт, невалідні типи предметів, нестачу ресурсів |
| `tests/4_marketplace.ts` | лістинг, делістинг, заборону прямого burn NFT, заборону прямого mint `MagicToken`, продаж предмета і винагороду продавця |

## Devnet Program IDs

Усі програми задеплоєні в `Solana Devnet`.

Deploy wallet / upgrade authority:

- `25kCmi4tYCntRwBS6cJMuELqpjhE8Wac3sF4BgRLgviM`

| Програма | Program ID | Explorer |
|---|---|---|
| `crafting` | `DTZuLBfdaxkydrkw3XpuTFSpABa1aJyLiNxMgZePnW2N` | [explorer](https://explorer.solana.com/address/DTZuLBfdaxkydrkw3XpuTFSpABa1aJyLiNxMgZePnW2N?cluster=devnet) |
| `item_nft` | `4cM5Hh3fDBie6zbs4CdM5zMmY9mR4V5DysU2tA82uNYT` | [explorer](https://explorer.solana.com/address/4cM5Hh3fDBie6zbs4CdM5zMmY9mR4V5DysU2tA82uNYT?cluster=devnet) |
| `magic_token` | `GJ8d58qKYkEwgaHcGUYJRJaZmnh8TswoVMdCeHTwgZ5R` | [explorer](https://explorer.solana.com/address/GJ8d58qKYkEwgaHcGUYJRJaZmnh8TswoVMdCeHTwgZ5R?cluster=devnet) |
| `marketplace` | `B6DQx2snK3Bq3bMJa8CpsvHjd13xn9DiHG4YaVT5RHMG` | [explorer](https://explorer.solana.com/address/B6DQx2snK3Bq3bMJa8CpsvHjd13xn9DiHG4YaVT5RHMG?cluster=devnet) |
| `resource_manager` | `FsLyXLCsbzZBtcXxgLHxDrEGsb1sUe1XGMnX2rwovbgd` | [explorer](https://explorer.solana.com/address/FsLyXLCsbzZBtcXxgLHxDrEGsb1sUe1XGMnX2rwovbgd?cluster=devnet) |
| `search` | `E2dxiFTvhxVK5DdxieeNPh14EfYmBE2vCwkehkHtzUEC` | [explorer](https://explorer.solana.com/address/E2dxiFTvhxVK5DdxieeNPh14EfYmBE2vCwkehkHtzUEC?cluster=devnet) |

## Деплой на Devnet

Рекомендований сценарій:

```powershell
solana config set --keypair .\wallets\localnet-admin.json --url devnet
npm run build
npm run deploy:devnet
```

Точковий деплой окремих програм:

```powershell
npm run deploy:devnet:resource_manager
npm run deploy:devnet:search
```

## Перевірка деплою

Перевірка однієї програми:

```powershell
solana program show DTZuLBfdaxkydrkw3XpuTFSpABa1aJyLiNxMgZePnW2N -u devnet -k .\wallets\localnet-admin.json
```

Перевірка всіх програм:

```powershell
$ids = @(
  "DTZuLBfdaxkydrkw3XpuTFSpABa1aJyLiNxMgZePnW2N",
  "4cM5Hh3fDBie6zbs4CdM5zMmY9mR4V5DysU2tA82uNYT",
  "GJ8d58qKYkEwgaHcGUYJRJaZmnh8TswoVMdCeHTwgZ5R",
  "B6DQx2snK3Bq3bMJa8CpsvHjd13xn9DiHG4YaVT5RHMG",
  "FsLyXLCsbzZBtcXxgLHxDrEGsb1sUe1XGMnX2rwovbgd",
  "E2dxiFTvhxVK5DdxieeNPh14EfYmBE2vCwkehkHtzUEC"
)

foreach ($id in $ids) {
  solana program show $id -u devnet -k .\wallets\localnet-admin.json
}
```

## Приклади взаємодії

Нижче наведено типові сценарії взаємодії. Деталі підготовки акаунтів, PDA і signer-ів реалізовані в `tests/helpers/utils.ts`.

### 1. Ініціалізація гри

Повний приклад: `tests/1_initialize.ts`

Що відбувається:

- створюється `GameConfig`
- створюються 6 ресурсних mint-акаунтів
- створюється mint `MagicToken`
- реєструється гравець

Ключові виклики:

```ts
await programs.resourceManager.methods.initializeGame([10, 15, 20, 25]).accounts(...).rpc();
await programs.resourceManager.methods.createResourceMint(0).accounts(...).rpc();
await programs.magicToken.methods.initializeMagicToken().accounts(...).rpc();
await programs.search.methods.registerPlayer().accounts(...).rpc();
```

### 2. Пошук ресурсів

Повний приклад: `tests/2_search.ts`

Що відбувається:

- гравець викликає `search_resources`
- програма перевіряє кулдаун
- програма мінтить 3 ресурси через CPI в `resource_manager`

Ключовий виклик:

```ts
await programs.search.methods
  .searchResources()
  .accounts({
    owner,
    player,
    gameConfig,
    mintAuthority,
    searchAuthority,
    resourceManagerProgram,
    tokenProgram: TOKEN_2022_PROGRAM_ID,
  })
  .remainingAccounts([...resourceMints, ...resourceTokenAccounts])
  .rpc();
```

### 3. Крафт NFT-предмета

Повний приклад: `tests/3_crafting.ts`

Що відбувається:

- перевіряється рецепт
- ресурси спалюються через CPI
- мінтиться NFT-предмет
- створюється `ItemMetadata`

Ключовий виклик:

```ts
await programs.crafting.methods
  .craftItem(itemType)
  .accounts({
    owner,
    gameConfig,
    craftingAuthority,
    nftAuthority,
    resourceManagerProgram,
    itemNftProgram,
    token2022Program: TOKEN_2022_PROGRAM_ID,
    tokenProgram: TOKEN_PROGRAM_ID,
    associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
    mplTokenMetadataProgram: MPL_TOKEN_METADATA_PROGRAM_ID,
    systemProgram: SystemProgram.programId,
    rent: SYSVAR_RENT_PUBKEY,
  })
  .remainingAccounts([...resourceMints, ...resourceAtas, nftMint, nftAta, itemMetadata, metadata, masterEdition])
  .rpc();
```

### 4. Лістинг, делістинг і продаж на маркетплейсі

Повний приклад: `tests/4_marketplace.ts`

Що відбувається:

- NFT переводиться в escrow маркетплейсу
- продавець може забрати NFT назад через `delist_item`
- під час `buy_item` NFT спалюється, а продавець отримує `MagicToken`

Ключові виклики:

```ts
await programs.marketplace.methods.listItem().accounts(...).rpc();
await programs.marketplace.methods.delistItem().accounts(...).rpc();
await programs.marketplace.methods.buyItem().accounts(...).rpc();
```

## Структура репозиторію

```text
programs/
  crafting/
  item_nft/
  magic_token/
  marketplace/
  resource_manager/
  search/
scripts/
tests/
wallets/
Anchor.toml
Cargo.toml
package.json
```

## Важливі примітки

- усі ресурсні токени використовують `Token-2022`
- усі критичні шляхи mint і burn закриті через PDA-authority
- production-логіка NFT використовує Metaplex metadata і master edition
- локальні PowerShell-скрипти є основним способом `build`, `test` і `deploy` у цьому середовищі
- прямий запуск `anchor build`, `anchor test` або `anchor deploy` з довільного Windows-шляху не є рекомендованим сценарієм; для стабільності треба використовувати repo-скрипти

## Автор

- Молчанов Олексій Костянтинович
- КН-4
- Рік: 2026
- Пошта: `o.molchanov@ukma.edu.ua`