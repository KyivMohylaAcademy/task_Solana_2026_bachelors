# Гра "Козацький бізнес"

**"Козацький бізнес"** — це повністю он-чейн блокчейн-гра на Solana, у якій гравець шукає ресурси, збирає їх, крафтить унікальні NFT-предмети, продає предмети на маркетплейсі за MagicToken. Всі операції відбуваються он-чейн через 6 взаємопов'язаних Solana-програм.

---

## Адреси програм (Program IDs)

| Програма | Program ID |
|----------|-----------|
| `resource_manager` | `8zAmJASqebv6CERevB3KqDZc6vyDvCDqRG5wSV7EZ3cb` |
| `magic_token` | `HY4hWFzgCFfzDef5W26ugUKPx6Pg5kuVgLMuda5HYFH3` |
| `item_nft` | `9r27oWNUyR2EnGjtsr5zNNYbPNACKrSiFD6hwwav4Y8e` |
| `search` | `AFWFKALMppdWQT3wy7j8fFvjMESsxGkk8BKpoEztoBoT` |
| `crafting` | `7uAUfNHuKDzpsQFshUbj8krBv9EmYB7ew9vHktgroycb` |
| `marketplace` | `H8pxNN6vd73EUTBwPUWo9DHnEvQQRp5GLRwbd8MCZhZ4` |

---

## Призначення програм

| Програма | Призначення |
|----------|-------------|
| `resource_manager` | Керування мінтом/спаленням ресурсів (SPL Token-2022) |
| `item_nft` | Керування створенням NFT-предметів (Metaplex) |
| `crafting` | Логіка крафту предметів з ресурсів |
| `search` | Логіка пошуку ресурсів з таймером |
| `marketplace` | Купівля/продаж предметів за MagicToken |
| `magic_token` | Програма для мінту MagicToken (тільки через Marketplace) |

---

## Інструкції з деплою

### Передумови

```bash
# Встановити Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Встановити Solana CLI
sh -c "$(curl -sSfL https://release.anza.xyz/stable/install)"

# Встановити Anchor CLI
cargo install --git https://github.com/coral-xyz/anchor avm --force
avm install 0.32.1
avm use 0.32.1

# Встановити залежності
yarn install
```

### Збірка

```bash
anchor build
```

### Тестування (локально)

```bash
anchor test
```

### Деплой на Devnet

```bash
# Налаштувати Solana CLI для Devnet
solana config set --url devnet

# Airdrop SOL для оплати деплою
solana airdrop 5

# Деплой всіх програм
anchor deploy --provider.cluster devnet

# Запустити скрипт ініціалізації
npx ts-node scripts/setup.ts
```

Також доступний автоматизований скрипт деплою, що виконує всі кроки за один запуск:

```bash
chmod +x scripts/deploy-devnet.sh
./scripts/deploy-devnet.sh
```

---

## Приклади взаємодії

### 1. Реєстрація гравця

```typescript
await searchProgram.methods
  .initializePlayer()
  .accounts({
    player: playerPda,
    owner: player.publicKey,
    systemProgram: SystemProgram.programId,
  })
  .signers([player])
  .rpc();
```

### 2. Пошук ресурсів

```typescript
const remainingAccounts = [];
for (let i = 0; i < 3; i++) {
  remainingAccounts.push({ pubkey: resourceMints[i], isSigner: false, isWritable: true });
  remainingAccounts.push({ pubkey: playerATAs[i], isSigner: false, isWritable: true });
}

await searchProgram.methods
  .searchResources()
  .accounts({
    player: playerPda,
    owner: player.publicKey,
    resourceAuthority: resourceAuthorityPda,
    resourceManagerProgram: resourceManagerProgram.programId,
    tokenProgram: TOKEN_2022_PROGRAM_ID,
  })
  .remainingAccounts(remainingAccounts)
  .signers([player])
  .rpc();
```

### 3. Крафт предмета

```typescript
await craftingProgram.methods
  .craftItem(0, "https://cossack.game/items/0")
  .accounts({
    player: player.publicKey,
    resourceAuthority: resourceAuthorityPda,
    itemAuthority: itemAuthorityPda,
    itemMint: craftMint.publicKey,
    itemMetadata: itemMetadataPda,
    playerItemTokenAccount: playerItemAta,
    metadata: metadataPda,
    resourceManagerProgram: resourceManagerProgram.programId,
    itemNftProgram: itemNftProgram.programId,
    metadataProgram: TOKEN_METADATA_PROGRAM_ID,
    tokenProgram: TOKEN_PROGRAM_ID,
    token2022Program: TOKEN_2022_PROGRAM_ID,
    systemProgram: SystemProgram.programId,
    rent: SYSVAR_RENT_PUBKEY,
  })
  .remainingAccounts(resourceBurnAccounts)
  .signers([player])
  .rpc();
```

### 4. Продаж на Marketplace

```typescript
await marketplaceProgram.methods
  .sellItem()
  .accounts({
    gameConfig: gameConfigPda,
    seller: player.publicKey,
    itemAuthority: itemAuthorityPda,
    itemMint: itemMint.publicKey,
    itemMetadata: itemMetadataPda,
    sellerItemTokenAccount: sellerItemAta,
    magicAuthority: magicAuthorityPda,
    magicTokenMint: magicTokenMint,
    sellerMagicTokenAccount: sellerMagicAta,
    itemNftProgram: itemNftProgram.programId,
    magicTokenProgram: magicTokenProgram.programId,
    splTokenProgram: TOKEN_PROGRAM_ID,
    token2022Program: TOKEN_2022_PROGRAM_ID,
  })
  .signers([player])
  .rpc();
```

### 5. Повний демо-цикл

```bash
./scripts/run-local.sh --demo
```