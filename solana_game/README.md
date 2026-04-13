# Козацький бізнес — Solana

On-chain game built with Anchor on Solana. Players gather resources, craft NFT items, and trade them on a marketplace for MagicToken.

---

## Program IDs (Devnet)

| Program | Address |
|---------|---------|
| `resource_manager` | `4rU7Ychxm4LUmzGBG7TExYu39ze2AGnTzrLksjoPvfPh` |
| `magic_token` | `7MqZonwzBaRYd3tChwm4tojvUn4QsPLxCP2G6uWfnjaX` |
| `search` | `DNxm661rhQsmdZZjchAd1bikVgdoTgDg2FGWk34VhZju` |
| `item_nft` | `AHBFf8YRHEYrpdj4NJiWWFWGrFX8Nia47yA6RgGreB8k` |
| `crafting` | `CBLFi67Mbe1RfTrzWbzoipEKjvcDJZxKRgm71kTgMc9a` |
| `marketplace` | `Gxm5RpJtsZ9jVuALLgGLi3nRTwcTxKoT48Dy9iyX8qWG` |

---

## Architecture

```
resource_manager   — mints/burns SPL Token-2022 resources; called via CPI only
magic_token        — mints MagicToken; callable only by marketplace via CPI
search             — awards 3 random resources per search (60s cooldown)
crafting           — burns resources and mints an NFT item via item_nft CPI
item_nft           — creates Metaplex NFT + ItemMetadata PDA; callable only by crafting
marketplace        — escrows NFT for sale, transfers to buyer, rewards seller with MagicToken
```

### Resources (SPL Token-2022, decimals = 0)

| ID | Name | Symbol |
|----|------|--------|
| 0 | Дерево | WOOD |
| 1 | Залізо | IRON |
| 2 | Золото | GOLD |
| 3 | Шкіра | LEATHER |
| 4 | Камінь | STONE |
| 5 | Алмаз | DIAMOND |

### Craftable Items (Metaplex NFT)

| Item | Recipe |
|------|--------|
| Шабля козака | Iron×3 + Wood×1 + Leather×1 |
| Посох старійшини | Wood×2 + Gold×1 + Diamond×1 |
| Броня характерника | Leather×4 + Iron×2 + Gold×1 |
| Бойовий браслет | Iron×4 + Gold×2 + Diamond×2 |

---

## Prerequisites

- [Rust](https://rustup.rs/) 1.89.0 (pinned in `rust-toolchain.toml`, installed automatically by rustup)
- [Solana CLI](https://docs.solana.com/cli/install-solana-cli-tools) 3.1.x
- [Anchor CLI](https://www.anchor-lang.com/docs/installation) = 1.0.0
- Node.js ≥ 18, Yarn

---

## Build & Deploy

```bash
# install JS dependencies
yarn install

# build all programs
anchor build

# deploy to devnet
anchor deploy --provider.cluster devnet
```

After deploying, verify program IDs match those in `Anchor.toml` and update them if a fresh deploy produced new addresses.

Once deployed, run the initialization script to create mints and bootstrap the game state:

```bash
ANCHOR_PROVIDER_URL=https://api.devnet.solana.com \
ANCHOR_WALLET=~/.config/solana/id.json \
yarn initialize
```

The wallet is used as the admin. Run this once — it creates all 6 resource mints, the MagicToken mint, and registers everything in the GameConfig PDA.

---

## Run Tests

Tests run against a local validator with a devnet account clone (Metaplex metadata program).

```bash
anchor test
```

The suite spins up a local validator, deploys all programs, runs setup, then executes the full integration suite across all 6 programs.

---

## Interaction Examples

### Initialize the game (admin only)

```typescript
const provider = anchor.AnchorProvider.env();
anchor.setProvider(provider);
const program = anchor.workspace.ResourceManager;

await program.methods.initializeGame()
  .accounts({ admin: provider.wallet.publicKey })
  .rpc();
```

### Search for resources (player)

```typescript
const searchProgram = anchor.workspace.Search;

// initialize player account once
await searchProgram.methods.initializePlayer()
  .accounts({ owner: player.publicKey })
  .signers([player])
  .rpc();

// search (usable once every 60 seconds)
await searchProgram.methods.searchResources()
  .accounts({ owner: player.publicKey })
  .remainingAccounts(/* see tests/helpers/search.ts — buildSearchRemAccounts */)
  .signers([player])
  .rpc();
```

### Craft an item

```typescript
const craftingProgram = anchor.workspace.Crafting;
const nftMint = Keypair.generate();

// item_type: 0=CossackSaber, 1=ElderStaff, 2=KharacternikArmor, 3=BattleBracelet
await craftingProgram.methods.craftItem(0, "https://your-metadata-uri/item.json")
  .accounts({ player: player.publicKey, metadataProgram: MPL_METADATA_ID })
  .remainingAccounts(/* see tests/helpers/crafting.ts — buildCraftRemAccounts */)
  .preInstructions([anchor.web3.ComputeBudgetProgram.setComputeUnitLimit({ units: 400_000 })])
  .signers([player, nftMint])
  .rpc();
```

### List an item on the marketplace

```typescript
const marketplace = anchor.workspace.Marketplace;

await marketplace.methods.listItem()
  .accounts({
    seller: player.publicKey,
    nftMint: nftMint.publicKey,
    itemMetadata: itemMetadataPda,
    listing: listingPda,
    sellerNftAta,
    escrowNftAta,
  })
  .signers([player])
  .rpc();
```

### Buy a listed item

```typescript
await marketplace.methods.buyItem()
  .accounts({
    buyer: buyer.publicKey,
    seller: seller.publicKey,
    listing: listingPda,
    nftMint: nftMint.publicKey,
    escrowNftAta,
    buyerNftAta,
    sellerMagicAta,
    magicMintAuthority: magicMintAuthPda,
    magicTokenMint,
    itemMetadata: itemMetadataPda,
  })
  .signers([buyer])
  .rpc();
```

For full working examples with PDA derivation, see [`tests/helpers/`](tests/helpers/) and the test files in [`tests/`](tests/).
