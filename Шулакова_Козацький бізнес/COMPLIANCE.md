# Матриця відповідності вимогам

Оцінка виконана за кодом і конфігурацією проєкту станом на **1 квітня 2026**.

## 1) Вимоги до коду

| №   | Вимога                                             | Статус                 | Покриття в проєкті                                                                                           |
| --- | -------------------------------------------------- | ---------------------- | ------------------------------------------------------------------------------------------------------------ |
| 1   | Мова програмування: Rust                           | Виконано               | Усі on-chain програми в `programs/*/src/lib.rs`.                                                             |
| 2   | Фреймворк: Anchor Framework (стабільна версія)     | Виконано               | `anchor-lang = 0.32.1`, `anchor-spl = 0.32.1` у `programs/*/Cargo.toml`.                                     |
| 3   | Мережа деплою: Solana Devnet                       | Виконано               | `Anchor.toml` (`[programs.devnet]`) + TS скрипти `scripts/deploy-devnet.ts`, `scripts/e2e-devnet.ts`.        |
| 4   | 100% покриття через `anchor test`                  | Виконано               | Інтеграційні тести покривають усі 6 програм у `tests/kozatskyi-business.ts`.                                 |
| 5   | Інструментарій: Anchor CLI, Solana CLI, TypeScript | Виконано               | Тести й скрипти використовують Anchor/Solana CLI та TypeScript.                                              |
| 6   | Скрипти на TypeScript (`@coral-xyz/anchor`)        | Виконано               | `tests/kozatskyi-business.ts`, `scripts/init-mints.ts`, `scripts/deploy-devnet.ts`, `scripts/e2e-devnet.ts`. |
| 7   | Документація: Rust doc comments (`///`)            | Виконано               | Публічні інструкції/акаунти/константи задокументовані в `programs/*/src/lib.rs`.                             |
| 8   | README: Program IDs, деплой, приклади взаємодії    | Виконано               | Оновлений `README.md` у папці проєкту.                                                                       |

## 2) Механіка ресурсів, NFT, доступів

| №   | Вимога                                                | Статус   | Покриття в проєкті                                                             |
| --- | ----------------------------------------------------- | -------- | ------------------------------------------------------------------------------ |
| 10  | 6 базових ресурсів                                    | Виконано | `GameConfig.resource_mints: [Pubkey; 6]`, тести створюють 6 mint-ів.           |
| 11  | Ресурси як SPL Token-2022 + MetadataPointer           | Виконано | `scripts/init-mints.ts` створює mint-и з `MetadataPointer` і metadata.         |
| 12  | `decimals = 0` для ресурсів                           | Виконано | Ініціалізація mint-ів з `decimals = 0` у тестах і `init-mints.ts`.             |
| 13  | Унікальні предмети як Metaplex NFT                    | Виконано | `item_nft::mint_item_via_crafting`: metadata + master edition.                 |
| 14  | Рецепт: Шабля козака                                  | Виконано | `crafting::recipe_for(item_type=0)`.                                           |
| 15  | Рецепт: Посох старійшини                              | Виконано | `crafting::recipe_for(item_type=1)`.                                           |
| 16  | Рецепт: Броня характерника (опц.)                     | Виконано | `crafting::recipe_for(item_type=2)`.                                           |
| 17  | Рецепт: Бойовий браслет (опц.)                        | Виконано | `crafting::recipe_for(item_type=3)`.                                           |
| 18  | Мінт ресурсів тільки через Crafting/Search            | Виконано | `resource_manager::mint_resources` перевіряє PDA caller (`search`/`crafting`). |
| 19  | Прямий мінт ресурсів через Token Program заборонено   | Виконано | Mint authority ресурсів — PDA `resource-authority`.                            |
| 20  | Контроль доступу через PDA + signer checks            | Виконано | Усі програми використовують PDA seeds + `require_keys_eq!`.                    |
| 21  | Спалення NFT лише під час продажу в Marketplace       | Виконано | `item_nft::burn_for_marketplace` дозволений тільки для PDA marketplace.        |
| 22  | Прямий burn NFT через Token Program заборонено        | Виконано | NFT ATA заморожується mint authority; burn і thaw керуються програмно.         |
| 23  | MagicToken можна отримати лише через Marketplace      | Виконано | `magic_token::mint_from_marketplace` приймає лише PDA marketplace.             |
| 24  | Прямий мінт MagicToken через Token Program заборонено | Виконано | Mint authority — PDA `magic-mint-authority`.                                   |
| 25  | Мінт MagicToken виключно через CPI з Marketplace      | Виконано | `marketplace::buy_item` -> CPI в `magic_token::mint_from_marketplace`.         |
| 26  | Після продажу MagicToken приходять продавцю           | Виконано | `marketplace::buy_item` мінтить в `seller_magic_ata`.                          |

## 3) Search / Crafting / Marketplace

| №   | Вимога                                                    | Статус   | Покриття в проєкті                                                  |
| --- | --------------------------------------------------------- | -------- | ------------------------------------------------------------------- |
| 27  | Search раз на 60 секунд                                   | Виконано | `search::search_resources`, `SEARCH_COOLDOWN_SECONDS = 60`.         |
| 28  | Search генерує 3 випадкові ресурси                        | Виконано | `search::search_resources` генерує 3 `resource_id` та мінтить суми. |
| 29  | Таймер реалізований он-чейн у PDA                         | Виконано | `search::Player.last_search_timestamp`.                             |
| 30  | Crafting перевіряє ресурси і підпис гравця                | Виконано | CPI burn у `resource_manager`; `owner: Signer`.                     |
| 31  | Під час крафту ресурси спалюються через CPI до Token-2022 | Виконано | `crafting::craft_item` -> `resource_manager::burn_resources`.       |
| 32  | Створюється NFT з унікальним mint                         | Виконано | `nft_mint: Signer` + PDA metadata для кожного mint.                 |
| 33  | NFT передається гравцю                                    | Виконано | Mint у `owner_nft_ata` у `item_nft::mint_item_via_crafting`.        |
| 34  | Створені предмети можна продавати                         | Виконано | `marketplace::buy_item`.                                            |
| 35  | Створені предмети можна передавати іншим гравцям          | Виконано | `item_nft::transfer_item`, `marketplace::trade_item`.               |
| 36  | Marketplace sale: NFT burn + MagicToken продавцю          | Виконано | `marketplace::buy_item` виконує обидва CPI.                         |
| 37  | Варіант із передачею NFT покупцю                          | Виконано | `marketplace::trade_item` переносить NFT і MagicToken.              |

## 4) Архітектура програм і PDA акаунти

| №   | Вимога                                                                      | Статус   | Покриття в проєкті                                        |
| --- | --------------------------------------------------------------------------- | -------- | --------------------------------------------------------- |
| 38  | `resource_manager`                                                          | Виконано | Є програма `programs/resource_manager`.                   |
| 39  | `item_nft`                                                                  | Виконано | Є програма `programs/item_nft`.                           |
| 40  | `crafting`                                                                  | Виконано | Є програма `programs/crafting`.                           |
| 41  | `search`                                                                    | Виконано | Є програма `programs/search`.                             |
| 42  | `marketplace`                                                               | Виконано | Є програма `programs/marketplace`.                        |
| 43  | `magic_token`                                                               | Виконано | Є програма `programs/magic_token`.                        |
| 44  | `Player { owner, last_search_timestamp, bump }`                             | Виконано | `search::Player`.                                         |
| 45  | `GameConfig { admin, resource_mints, magic_token_mint, item_prices, bump }` | Виконано | `resource_manager::GameConfig`.                           |
| 46  | `ItemMetadata { item_type, owner, mint, bump }`                             | Виконано | `item_nft::ItemMetadata` (містить також `token_account`). |

## 5) Вимоги до тестування

| №   | Вимога                                        | Статус   | Покриття в проєкті                                     |
| --- | --------------------------------------------- | -------- | ------------------------------------------------------ |
| 47  | Тести через `anchor test`                     | Виконано | Налаштовано `package.json` (`yarn test`).              |
| 48  | Покриття мінтингу/спалення ресурсів           | Виконано | Негативні direct mint/burn + burn у crafting сценарії. |
| 49  | Покриття крафту NFT                           | Виконано | Тест `craft_item`, перевірка metadata і балансу NFT.   |
| 50  | Покриття таймера Search (60 секунд)           | Виконано | Перевірка успішного 1-го пошуку і відхилення 2-го.     |
| 51  | Покриття продажу/купівлі у Marketplace        | Виконано | Тести `buy_item` і `trade_item`.                       |
| 52  | MagicToken мінтиться тільки через Marketplace | Виконано | Негативний тест direct mint у `magic_token`.           |
| 53  | Перевірки прав доступу (PDA authority)        | Виконано | Набір негативних тестів на неавторизовані виклики.     |

## 6) Важливі зауваження з загального README

| №   | Вимога                                                   | Статус   | Покриття в проєкті                                |
| --- | -------------------------------------------------------- | -------- | ------------------------------------------------- |
| 54  | Не використовувати Solidity/EVM                          | Виконано | Проєкт повністю на Rust + Anchor/Solana.          |
| 55  | Деплой усіх програм у Devnet                             | Виконано | `Anchor.toml` + `scripts/deploy-devnet.ts`.       |
| 56  | MagicToken може бути замінений іншим SPL Token для тесту | Виконано | `magic_token_mint` задається у `initialize_game`. |
| 57  | Таймер 60 секунд має бути он-чейн                        | Виконано | `search::Player.last_search_timestamp`.           |
| 58  | Усі транзакції мають бути підписані owner                | Виконано | `Signer` перевірки в критичних інструкціях.       |
