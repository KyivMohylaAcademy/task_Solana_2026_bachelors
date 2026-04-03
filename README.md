# Козацький бізнес — Solana On-Chain Game

A fully on-chain game built on Solana using the Anchor framework. Players search for resources, craft unique NFT items, transfer them between wallets, and trade them on a decentralised marketplace for MagicToken currency.

---

## Program IDs (Configured; Devnet Deployment Pending)

These are the program IDs configured in this workspace and used by local build/test flows. Devnet deployment is not yet confirmed on-chain.

| Program | Address |
|---------|---------|
| resource_manager | `FwRhimCPgRKjDSJ9io1r9r4AMGeXUdfzZqoqdYyjZpSt` |
| magic_token | `4Y2EU2aWGKNfRZH5TzabeZcc8dmNELcxQt6SMEgYqLGk` |
| item_nft | `5MHy1p3EFXXQXvJjBeqJfSVwKzi2qnGCVKkV3vBYt1d7` |
| search | `2TLQQzxvsbNCSFL847pXGog5VYvQ9kvZVkSW25cKcQsA` |
| crafting | `2sBgFj6GYAX5UAgnnYakKLnMMmtAjD7nF525kenqHxaP` |
| marketplace | `C36bEqBzp8XSQpLxPdbX2fphsnNMibKJZpAvhtB5GGmB` |

---

## Architecture

The game comprises six inter-dependent Anchor programs communicating via CPI:

```
┌──────────────┐       ┌──────────────────┐
│    search    │──CPI──▶ resource_manager │──mint Token-2022 resources
└──────────────┘       └──────────────────┘

┌──────────────┐       ┌──────────────────┐
│   crafting   │──CPI──▶ resource_manager │──burn recipe resources
│              │──CPI──▶     item_nft     │──mint NFT item
└──────────────┘       └──────────────────┘

┌──────────────┐       ┌──────────────────┐
│ marketplace  │──CPI──▶     item_nft     │──burn NFT or transfer escrowed NFT
│              │──CPI──▶   magic_token    │──mint MagicToken reward
└──────────────┘       └──────────────────┘
```

### Program Responsibilities

| Program | Role |
|---------|------|
| **resource_manager** | Manages `GameConfig`, creates the 6 Token-2022 resource mints with `MetadataPointer`, and exposes CPI-gated mint/burn endpoints |
| **magic_token** | Creates a single Token-2022 MagicToken mint; CPI-gated minting callable only by `marketplace` |
| **item_nft** | Mints Metaplex NFT items, stores `ItemMetadata`, supports player-to-player transfer, and allows CPI-gated burn/escrow release |
| **search** | Player-facing program for cooldown-based resource foraging; mints exactly 3 resources through `resource_manager` CPI |
| **crafting** | Validates official recipes, burns resources via `resource_manager` CPI, and mints NFT items via `item_nft` CPI |
| **marketplace** | Supports instant sell flow (burn NFT → receive MagicToken), plus P2P list/buy flow in escrow for MagicToken |

### On-Chain Accounts (PDAs)

```text
GameConfig            — seeds: ["game-config"]
ResourceAuthority     — seeds: ["resource-authority"]
ResourceMint          — seeds: ["resource-mint", resource_index]
Player                — seeds: ["player", player_pubkey]
SearchAuthority       — seeds: ["search-authority"]
CraftingAuthority     — seeds: ["crafting-authority"]
ItemAuthority         — seeds: ["item-authority"]
ItemMetadata          — seeds: ["item-metadata", nft_mint]
MarketplaceAuthority  — seeds: ["marketplace-authority"]
Listing               — seeds: ["listing", nft_mint]
MagicAuthority        — seeds: ["magic-authority"]
MagicTokenMint        — seeds: ["magic-token-mint"]
```

---

## Resources (SPL Token-2022)

All resource mints are SPL Token-2022, have `decimals = 0`, are PDA-controlled, and store metadata through the `MetadataPointer` extension.

| ID | Name | Symbol | Decimals |
|----|------|--------|----------|
| 0 | WOOD | WOOD | 0 |
| 1 | IRON | IRON | 0 |
| 2 | GOLD | GOLD | 0 |
| 3 | LEATHER | LEATHER | 0 |
| 4 | STONE | STONE | 0 |
| 5 | DIAMOND | DIAMOND | 0 |

## Crafting Recipes

| Item | Wood | Iron | Gold | Leather | Stone | Diamond |
|------|------|------|------|---------|-------|---------|
| Шабля козака | 1 | 3 | 0 | 1 | 0 | 0 |
| Посох старійшини | 2 | 0 | 1 | 0 | 0 | 1 |
| Броня характерника | 0 | 2 | 1 | 4 | 0 | 0 |
| Бойовий браслет | 0 | 4 | 2 | 0 | 0 | 2 |

## MagicToken Prices

| Item | Price (MagicToken) |
|------|--------------------|
| Шабля козака | 100 |
| Посох старійшини | 200 |
| Броня характерника | 300 |
| Бойовий браслет | 400 |

---

## Prerequisites

- **Rust** with Solana SBF support
- **Solana CLI** `1.18.x`
- **Anchor CLI** `0.30.1`
- **Node.js**
- **npm**
- **Git Bash on Windows** is recommended for the `anchor test` helper flow

## Setup

```bash
# Install JS dependencies
npm install

# TypeScript typecheck
npx tsc --noEmit

# Build all programs
anchor build
```

On this Windows workspace, the safer helper build is:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/anchor-build.ps1
```

---

## Running Tests

The integration suite covers all six programs: initialization, player registration, resource searching, crafting success/failure, NFT transfer, marketplace sell flow, marketplace purchase flow, and security restrictions around mint authorities and CPI gates.

```bash
anchor test
```

Windows-safe helper:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/anchor-test.ps1
```

For the full local validator + deploy + Mocha flow:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/run-local-tests.ps1
```

This flow will:
1. Build all six programs
2. Sync deployable `.so` artifacts
3. Start `solana-test-validator`
4. Deploy all six programs locally
5. Run the integration test suite

### Test Files

| File | Scope |
|------|-------|
| `tests/game.spec.ts` | End-to-end integration coverage for all 6 programs and all required flows |
| `tests/helpers/game.ts` | Shared PDAs, program IDs, token helpers, and test utilities |

---

## Deploy to Devnet

### Automated (recommended on Windows)

```powershell
powershell -ExecutionPolicy Bypass -File scripts/deploy-anchor.ps1 -Cluster devnet
```

The script will:
1. Run the workspace build helper
2. Sync deployable artifacts into `target/deploy`
3. Run `anchor deploy --provider.cluster devnet`

### Manual

```bash
# 1. Switch to devnet
solana config set --url devnet

# 2. Check wallet balance
solana balance --url devnet

# 3. Build
anchor build

# 4. Deploy
anchor deploy --provider.cluster devnet

# 5. Initialize on-chain state
npm run script:init-game
```

### Current Devnet Status

Devnet deployment has **not** been confirmed yet.

What was already attempted:

- `solana balance --url devnet` returned `0 SOL`
- `solana airdrop 2 --url devnet` failed due to rate limiting
- `anchor deploy --provider.cluster devnet` failed because the configured wallet had insufficient funds

Current concrete blocker:

- the wallet `3WvgRPYnLowa1tow6ogCQrZpGxx3kVpeSuuenS9zfNjn` needs at least `1.68596952 SOL` plus transaction fee on Devnet

No fake devnet transaction signatures or fake deployed addresses are included in this README.

---

## Interaction Examples

### Initialize the Game

```bash
npm run script:init-game
```

This creates:
- the Token-2022 MagicToken mint
- the six Token-2022 resource mints
- the `GameConfig` PDA

### Register a Player

```bash
npm run script:create-player
```

This creates the player's `Player` PDA and pre-creates resource token accounts.

### Search for Resources

```bash
npm run script:search
```

Each search:
- mints exactly 3 resources
- enforces a strict 60 second on-chain cooldown

### Craft an Item

```bash
npm run script:craft -- saber
npm run script:craft -- staff
npm run script:craft -- armor
npm run script:craft -- bracelet
```

### Transfer an NFT to Another Player

```bash
npm run script:transfer -- <ITEM_MINT> <RECIPIENT_PUBKEY>
```

### Sell an Item Instantly

```bash
npm run script:sell -- <ITEM_MINT>
```

This burns the NFT through marketplace logic and mints MagicToken through CPI.

### List and Buy an Item in P2P Marketplace

```bash
npm run script:list -- <ITEM_MINT>
npm run script:buy -- <ITEM_MINT> <SELLER_PUBKEY>
```

---

## Security Model

- **PDA-only authorities** — users are never mint authorities for resources, NFTs, or MagicToken
- **Token-2022 resource control** — resource minting is only possible through `search -> resource_manager`; resource burning is only possible through `crafting -> resource_manager`
- **CPI-gated NFT lifecycle** — item NFTs are minted only by `crafting -> item_nft`; NFT burn is allowed only by `marketplace -> item_nft`
- **Marketplace purchase safety** — listed NFTs move into marketplace escrow and are released only through marketplace logic
- **MagicToken restriction** — MagicToken is minted only through `marketplace -> magic_token`
- **Signer and ownership checks** — player actions require the player signature; token accounts and metadata ownership are validated on-chain
- **Cooldown enforcement** — `search` stores `last_search_timestamp` inside the `Player` PDA and rejects early searches
- **Cross-program authority checks** — foreign PDAs are validated against the correct calling program ID before CPI-protected actions are honored

---

## Project Structure

```text
solana-anchor/
├── Anchor.toml
├── Cargo.toml
├── package.json
├── tsconfig.json
├── libraries/
│   └── game_common/
├── programs/
│   ├── resource_manager/
│   ├── magic_token/
│   ├── item_nft/
│   ├── search/
│   ├── crafting/
│   └── marketplace/
├── scripts/
│   ├── anchor-build.ps1
│   ├── anchor-test.ps1
│   ├── deploy-anchor.ps1
│   ├── run-local-tests.ps1
│   ├── sync-sbf-artifacts.ps1
│   ├── init-game.ts
│   ├── create-player.ts
│   ├── search-resources.ts
│   ├── craft-item.ts
│   ├── sell-item.ts
│   ├── list-item.ts
│   ├── buy-item.ts
│   └── transfer-item.ts
└── tests/
    ├── game.spec.ts
    └── helpers/
        └── game.ts
```

---

## License

No separate license file is currently included in this workspace.
