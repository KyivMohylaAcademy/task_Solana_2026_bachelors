# Козацький бізнес на Solana

Реалізація домашнього проєкту для Solana/Anchor за мотивами гри "Козацький бізнес".

## Опис

Проєкт реалізує ігрову систему з:
- базовими ресурсами як SPL Token-2022
- створенням предметів через crafting
- пошуком ресурсів з таймером
- продажем предметів через marketplace
- винагородою в MagicToken
- контролем доступу через PDA та signer checks

## Архітектура

Проєкт складається з 6 окремих програм:

- `resource_manager` — керує конфігурацією гри, перевіркою resource mint-ів, mint/burn ресурсів
- `item_nft` — керує створенням і спаленням NFT-предметів та `ItemMetadata`
- `crafting` — спалює ресурси за рецептом і створює предмет
- `search` — видає 3 випадкові ресурси з cooldown 60 секунд
- `marketplace` — продає предмет і нараховує MagicToken
- `magic_token` — окрема програма для mint `MagicToken`, доступна тільки через marketplace

## Program IDs

Локальні Program IDs, отримані під час деплою:

- `item_nft`: `FYcbrKztS9kxjW949dS5ET1asBVRaTg2Hgp9J2R3cKbZ`
- `magic_token`: `DF3ZhazBVamb8oTNPv7TRk4S4AMqHv5ANa9DQiCaCuqD`
- `marketplace`: `AV5mx5qccLS62SNkDGQF7XhuJ5GznzANexxa7arEovjU`
- `resource_manager`: `DFzD1Avp1xGYnbED7Qd9W5Swx6iRxjJ7gfwHxskh4Uwi`
- `search`: `AnWj99hEqzP7jS7LEcmTS1uLmMuF7ujmEFbRByH5zdte`
- `crafting`: `6HaaK9iTiaNnMRBxZF2yKoMBBLXWeZGgYFsdC7PrzMGq`

## Основні акаунти

### Player

```rust
#[account]
pub struct Player {
    pub owner: Pubkey,
    pub last_search_timestamp: i64,
    pub bump: u8,
}
```

### GameConfig

```rust
#[account]
pub struct GameConfig {
    pub admin: Pubkey,
    pub resource_mints: [Pubkey; 6],
    pub magic_token_mint: Pubkey,
    pub item_prices: [u64; 4],
    pub bump: u8,
}
```

### ItemMetadata

```rust
#[account]
pub struct ItemMetadata {
    pub item_type: u8,
    pub owner: Pubkey,
    pub mint: Pubkey,
    pub bump: u8,
}
```

## Базові ресурси

У грі використовуються 6 ресурсів:
- `WOOD`
- `IRON`
- `GOLD`
- `LEATHER`
- `STONE`
- `DIAMOND`

Усі ресурси створюються як Token-2022 з `decimals = 0`.

## Предмети і рецепти

Підтримані предмети:

- Шабля козака: `3 IRON + 1 WOOD + 1 LEATHER`
- Посох старійшини: `2 WOOD + 1 GOLD + 1 DIAMOND`
- Броня характерника: `4 LEATHER + 2 IRON + 1 GOLD`
- Бойовий браслет: `4 IRON + 2 GOLD + 2 DIAMOND`

## Логіка безпеки

У проєкті реалізовано:
- PDA-based access control
- обмеження mint ресурсів тільки через дозволені програми
- обмеження mint `MagicToken` тільки через `marketplace`
- burn NFT тільки через `marketplace`
- owner/signer перевірки в критичних інструкціях

## Search

`search` дозволяє гравцю:
- запускати пошук не частіше ніж 1 раз на 60 секунд
- отримувати 3 випадкові ресурси за один виклик

Cooldown зберігається ончейн у `Player`.

## Crafting

`crafting`:
- перевіряє рецепт
- спалює потрібні ресурси
- створює NFT-предмет
- записує `ItemMetadata`

## Marketplace

`marketplace`:
- приймає NFT-предмет продавця
- спалює NFT
- нараховує продавцю `MagicToken` за ціною з `GameConfig`

## MagicToken

`magic_token`:
- створює та обслуговує mint `MagicToken`
- не дозволяє довільний mint
- видає токени тільки через CPI із `marketplace`

## Структура проєкту

```text
programs/
  resource_manager/
  item_nft/
  crafting/
  search/
  marketplace/
  magic_token/

tests/
  game-flow.test.ts
```

## Як запустити

### 1. Встановити JS-залежності

```bash
yarn install
```

### 2. Зібрати проєкт

```bash
cargo build
anchor build
```

### 3. Запустити локальний валідатор

```bash
solana-test-validator -r
```

### 4. Запустити тести

В окремому терміналі:

```bash
anchor test --skip-build --skip-local-validator
```

## Тести

У проєкті є TypeScript тест `tests/game-flow.test.ts`, який покриває:
- ініціалізацію конфігурації гри
- перевірку доступу до mint
- пошук ресурсів
- cooldown 60 секунд
- crafting предметів
- продаж предметів
- mint `MagicToken`

## Примітка

Program IDs у цьому README наведені для локального запуску. Для окремого деплою в інше середовище IDs можуть змінюватися.
