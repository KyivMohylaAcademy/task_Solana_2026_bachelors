# Козацький бізнес

Реалізація завдання як набору Anchor-програм для Solana. Проєкт покриває повний цикл гри: ініціалізацію конфігурації, пошук ресурсів, крафт NFT-предметів і продаж предметів за `MagicToken`.

## Що реалізовано

- 6 ресурсів як SPL Token-2022 з `decimals = 0`: `WOOD`, `IRON`, `GOLD`, `LEATHER`, `STONE`, `DIAMOND`
- 4 предмети як NFT:
  - Шабля козака
  - Посох старійшини
  - Броня характерника
  - Бойовий браслет
- cooldown 60 секунд на пошук ресурсів
- burn ресурсів під час крафту
- mint NFT після успішного крафту
- продаж NFT за фіксовану кількість `MagicToken`

## Program IDs

| Program | Program ID |
|---|---|
| `resource_manager` | `2kwm1SqyZQqLyhnV6e9aFjBuf2xHorfWwKeszfq3Q2W5` |
| `search` | `29xzFzcHVF3y1M44psCdP1Wwc4VbjVgtsDg4JkssRYVZ` |
| `crafting` | `G636oPG2NH7DEXMLnqrZPyMZ6exRee3pgnTA5qso1BiV` |
| `item_nft` | `93UReHmSA8sczSP1wjAPniSNuYkjErNaPxj1jkNbdfgU` |
| `marketplace` | `9V4twoe4BPyb7k6DbmfvMG9V2h6dLWZ7wngxos2pXj2` |
| `magic_token` | `HJp4Mdz6KSffVHLFVppmAX4EmRni7YFWrMxVpp1b6E3B` |

## Архітектура

У проєкті 6 програм:

- `resource_manager` створює `GameConfig`, мінти ресурсів і мінт `MagicToken`
- `search` створює `Player` PDA і видає 3 ресурси за один пошук
- `crafting` перевіряє рецепт, спалює ресурси й викликає mint NFT
- `item_nft` створює NFT предмета і metadata акаунти Metaplex
- `marketplace` спалює NFT і нараховує `MagicToken`
- `magic_token` дозволяє мінт `MagicToken` тільки через marketplace

Основні PDA:

- `GameConfig` зберігає resource mints, `MagicToken` mint і ціни предметів
- `Player` зберігає власника і час останнього пошуку
- `ItemMetadata` зберігає тип предмета і mint NFT
- `magic_token_authority` керує мінтом `MagicToken`
- `marketplace_authority` авторизує burn NFT і mint `MagicToken`

## Як працює логіка

### 1. Ініціалізація гри

Створюється `GameConfig`, 6 мінтів ресурсів і мінт `MagicToken`. Ціни предметів зберігаються в `GameConfig.item_prices`.

### 2. Пошук ресурсів

Для кожного гравця створюється `Player` PDA. Пошук можна запускати раз на 60 секунд. За один виклик гравець отримує 3 ресурси.

### 3. Крафт

Програма перевіряє рецепт предмета, спалює потрібні ресурси через Token-2022 і мінтить NFT предмета на акаунт гравця.

### 4. Продаж предмета

`marketplace` працює як redemption-flow: гравець продає предмет системі, NFT спалюється, а натомість гравець отримує `MagicToken` за фіксованою ціною.

## Безпека

- ресурси мінтяться тільки через `search -> resource_manager`
- `MagicToken` мінтиться тільки через `marketplace -> magic_token`
- NFT можна спалити тільки через marketplace-flow
- для продажу предмета потрібен підпис власника NFT
- рецепти і мінти ресурсів звіряються з `GameConfig`

## Тести

Покриті основні сценарії:

- ініціалізація `GameConfig` і мінтів
- створення `Player`
- пошук 3 ресурсів і перевірка cooldown
- крафт NFT з burn ресурсів
- продаж NFT за `MagicToken`
- заборона прямого мінту `MagicToken` поза marketplace

Локальна перевірка:

```bash
yarn tsc --noEmit
NO_DNA=1 anchor test --provider.cluster localnet
```

Результат: `7 passing`.

## Запуск локально

Вимоги:

- Rust `1.89.0`
- Solana CLI
- Anchor CLI
- Node.js 18+
- Yarn

Команди:

```bash
yarn install
anchor build
yarn localnet
```

В іншому терміналі:

```bash
yarn script:initialize-game
yarn script:init-player
yarn script:search
yarn script:craft --item 0
yarn script:sell-item --mint <ITEM_MINT>
```

Повний демо-сценарій:

```bash
yarn script:demo-flow --item 0
```

## Деплой на devnet

```bash
solana config set --url devnet
anchor build
anchor deploy
```

Приклади взаємодії з `devnet`:

```bash
yarn script:initialize-game --url https://api.devnet.solana.com
yarn script:init-player --url https://api.devnet.solana.com
yarn script:search --url https://api.devnet.solana.com
```
