# Kozatskyi Biznes

Проєкт представляє backend гри, у якій гравець:
- шукає ресурси
- крафтить предмети (NFT)
- продає предмети в marketplace
- отримує MagicToken як винагороду

Архітектура побудована як набір окремих програм, що взаємодіють через CPI.

---

# Архітектура

У проєкті реалізовано 6 програм:

### resource_manager
зберігає GameConfig та керує ресурсами (Token-2022):
- створення 6 ресурсних mint-ів
- mint ресурсів
- burn ресурсів
- перевірка authority через PDA
- виклики з інших програм через CPI

### item_nft
відповідає за NFT предмети:
- mint NFT через crafting
- зберігання ItemMetadata
- transfer між гравцями
- burn при продажу в marketplace

### search
реалізує пошук ресурсів:
- on-chain cooldown 60 секунд
- генерація 3 випадкових ресурсів
- claim ресурсів через CPI виклик resource_manager
- використовується Player PDA

### crafting
реалізує крафт:
- перевірка рецепта
- burn необхідних ресурсів
- mint NFT предмета через CPI виклик item_nft

### marketplace
реалізує продаж предметів:
- burn NFT предмета
- mint MagicToken продавцю через CPI виклик magic_token

### magic_token
відповідає за MagicToken:
- створення mint
- mint дозволений лише через CPI виклик з marketplace

---

# Основний функціонал

У проєкті реалізовано:

- 6 базових ресурсів як Token-2022 (decimals = 0)
- GameConfig account
- Player account
- ItemMetadata account
- search з cooldown 60 секунд
- mint 3 ресурсів після search
- crafting NFT предметів за рецептами
- burn ресурсів під час crafting
- marketplace з продажем предметів
- burn NFT при продажу
- mint MagicToken продавцю
- перевірки доступу через PDA і signer checks
- взаємодія програм через CPI
- TypeScript тести

---

# Ресурси

У грі використовується 6 ресурсів:

| id | ресурс |
|----|-------|
| 0 | wood |
| 1 | iron |
| 2 | gold |
| 3 | leather |
| 4 | stone |
| 5 | diamond |

decimals = 0

---

# Рецепти

Приклади рецептів:

Sabre:
- 3 iron
- 1 wood
- 1 leather

Staff:
- 2 wood
- 1 gold
- 1 diamond

Crafting виконується через програму crafting з перевіркою достатньої кількості ресурсів.

---

# Тести

Реалізовано TypeScript integration tests.

Покрито сценарії:

- initialize game config
- search cooldown
- отримання ресурсів після search
- mint і burn ресурсів
- crafting NFT предметів
- перевірка рецептів
- marketplace продаж
- mint MagicToken тільки через marketplace
- повний flow гри

---

# Як запустити

### встановлення залежностей
yarn install

### збірка
anchor build

### запуск тестів
anchor test

---

# Deploy

локальний запуск:

anchor build
anchor test

деплой на devnet:

anchor build
anchor deploy --provider.cluster devnet

# Devnet deploy

Program IDs (Devnet):

search: 7g14skS542MdY4hGRcKsG2PxnEXGYVgZM92warZRVpgN  
crafting: 4ggq4HGsAc7RPQmRmEeVWQqwFH89yZX6qxmmJe7bqyws  
item_nft: B9KVF4Xg2hd9jYriYZbffVMuErWoqZLtgUsRtfsp5nXc  
marketplace: 4S9WTq5powDHQtBjCKDZvJgUDHib7XxbUkMQvqm3Zm7A  
resource_manager: FBF1oqkiWKFeANS37ndSjWUxn2ShQXbx1VGtr4vCNLy4  
magic_token: BdKxvKMUpwL7Te2NbwVazkatyGUdzqmT9XuuDEhwqYb2  

Explorer links:

https://explorer.solana.com/address/7g14skS542MdY4hGRcKsG2PxnEXGYVgZM92warZRVpgN?cluster=devnet  
https://explorer.solana.com/address/4ggq4HGsAc7RPQmRmEeVWQqwFH89yZX6qxmmJe7bqyws?cluster=devnet  
https://explorer.solana.com/address/B9KVF4Xg2hd9jYriYZbffVMuErWoqZLtgUsRtfsp5nXc?cluster=devnet  
https://explorer.solana.com/address/4S9WTq5powDHQtBjCKDZvJgUDHib7XxbUkMQvqm3Zm7A?cluster=devnet  
https://explorer.solana.com/address/FBF1oqkiWKFeANS37ndSjWUxn2ShQXbx1VGtr4vCNLy4?cluster=devnet  
https://explorer.solana.com/address/BdKxvKMUpwL7Te2NbwVazkatyGUdzqmT9XuuDEhwqYb2?cluster=devnet

---

# Приклад використання 

1. initialize game

створюється GameConfig і resource mint-и

2. player initialize

створюється Player PDA

3. search resources

гравець викликає search  
перевіряється cooldown 60 секунд  
генеруються 3 ресурси  

4. claim resources

ресурси мінтяться через CPI виклик resource_manager

5. crafting

ресурси списуються  
створюється NFT предмет через item_nft

6. marketplace sell

NFT спалюється  
гравець отримує MagicToken через CPI виклик magic_token