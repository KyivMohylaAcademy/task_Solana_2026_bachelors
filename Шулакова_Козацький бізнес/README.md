# Шулакова — Козацький бізнес (Solana / Anchor)

Мультипрограмний проєкт на Anchor для гри Козацький бізнес.

## Program IDs

| Програма           | Program ID                                     |
| ------------------ | ---------------------------------------------- |
| `resource_manager` | `G5AyDeysXW9aZohFtEH37M1TavtqgysnStJhkQVCNxtK` |
| `item_nft`         | `HwHFzeKMP3pCW2gEo4s1HTZ5camnjiAv7UjnrgrZ6Wfa` |
| `magic_token`      | `EApme71CfjrdH4UEsTRwKVvCyoKDqTbByurUvZSvmp7U` |
| `search`           | `9n7vWXyeeTH8Qv4zC6mFFhEeGjwbG1LKDV5ni5H6tEEp` |
| `crafting`         | `dtxvpAKVWntxiLckJyX2CBuB7B3cFxqwSQsGQkd97kG`  |
| `marketplace`      | `EYUdhNpcBMk3qkxtpExJyCt3CfBsUN19qxDNRAmCuM7m` |

## Реалізовано

- 6 обов’язкових програм за ТЗ.
- Search з on-chain cooldown (60 секунд).
- Crafting із 4 рецептами та burn ресурсів через CPI.
- NFT через Metaplex (metadata + master edition).
- Marketplace у двох режимах:
  - `buy_item`: спалення NFT + мінт MagicToken продавцю.
  - `trade_item`: передача NFT покупцю + оплата MagicToken.
- Жорсткі перевірки доступу через PDA authority та signer checks.

## Швидкий старт

```bash
cd "Шулакова_Козацький бізнес"
yarn install
anchor build
yarn test
```

## Скрипти

| Команда                                 | Призначення                                                                           |
| --------------------------------------- | ------------------------------------------------------------------------------------- |
| `yarn test`                             | Локальний інтеграційний прогін через `anchor test`.                                   |
| `yarn test:fast`                        | Швидкий локальний прогін для тестового feature режиму.                                |
| `yarn deploy:devnet`                    | Повний деплой усіх програм на Devnet з перевіркою балансу та верифікацією Program ID. |
| `yarn deploy:devnet:one <program_name>` | Деплой однієї програми на Devnet.                                                     |
| `yarn test:devnet:e2e`                  | E2E прогін тестів проти Devnet без локального валідатора.                             |
| `yarn init:mints`                       | Створення 6 ресурсних Token-2022 mint-ів і MagicToken mint із MetadataPointer.        |

## Підготовка базових ресурсів (Token-2022 + MetadataPointer)

```bash
yarn init:mints
```

Опціонально можна вказати базовий URI метаданих:

```bash
METADATA_BASE_URI="https://your-domain.example/kozatskyi" yarn init:mints
```

Скрипт виведе готові адреси mint-ів для `resource_manager.initialize_game`.

## Матриця відповідності вимогам

Повна таблиця покриття всіх пунктів із загального `README`:

- [COMPLIANCE.md](./COMPLIANCE.md)