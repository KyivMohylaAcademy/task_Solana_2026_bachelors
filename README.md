# Cossack Business for Solana

Anchor-based implementation of the WhiteBIT test assignment for a six-program on-chain game on Solana.

## Status

- Local build passes with `Anchor 0.30.1`.
- All four integration suites pass locally.
- The documented runner executes the TypeScript integration suites against a WSL-based `solana-test-validator`.
- Native Windows `solana-test-validator.exe` is intentionally not the primary path here because it was less reliable than WSL in this setup.

## Toolchain Decision

As of March 28, 2026, the latest upstream stable `anchor-lang` release is `0.32.1`.

This repository intentionally remains pinned to `Anchor 0.30.1` instead of upgrading in place. The reason is practical, not accidental:

- the repository ships a bundled local `anchor.exe 0.30.1`
- the local Solana toolchain bundled with the repo is `1.18.26`
- the current Windows + WSL validation flow is already green and reproducible on that exact pair

Upgrading the full stack to the latest Anchor release would require a coordinated migration of the Rust crates, the TypeScript client, the bundled CLI, and the Solana/Agave toolchain. That is a separate migration task, so this submission keeps the working pinned toolchain and documents the deviation explicitly.

## Program IDs

The repository is configured with fixed program IDs in `Anchor.toml`.

| Program | Program ID |
|---|---|
| `resource_manager` | `Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS` |
| `magic_token` | `Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnT` |
| `search` | `Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnU` |
| `item_nft` | `Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnV` |
| `crafting` | `Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnW` |
| `marketplace` | `Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnX` |

## Implemented Features

### `resource_manager`

- Stores global `GameConfig`.
- Creates six Token-2022 resource mints with `MetadataPointer`.
- Restricts resource mint and burn flow to authorized CPI paths.

### `magic_token`

- Creates the Token-2022 `MagicToken` mint.
- Restricts minting to CPI calls from `marketplace`.

### `search`

- Registers players in PDA accounts.
- Enforces the on-chain cooldown.
- Mints exactly three Token-2022 resources per successful search.

### `crafting`

- Validates recipe requirements.
- Burns Token-2022 resources through `resource_manager`.
- Mints NFT items through `item_nft`.

### `item_nft`

- Creates NFT mint, ATA, and item metadata PDA.
- Restricts NFT minting to CPI calls from `crafting`.
- Restricts NFT burn flow to CPI calls from `marketplace`.

### `marketplace`

- Lists NFTs in escrow.
- Allows seller-only delisting.
- Burns sold NFTs and rewards the seller with `MagicToken`.

## Test Coverage

The integration suites cover:

- initialization and PDA setup
- Token-2022 mint creation and access control
- search cooldown behavior
- crafting and resource burn flow
- marketplace listing, delisting, sale, NFT burn, and MagicToken reward flow
- rejection of direct unauthorized mint and burn instructions

Test files:

- `tests/1_initialize.ts`
- `tests/2_search.ts`
- `tests/3_crafting.ts`
- `tests/4_marketplace.ts`

## Prerequisites

### Windows / PowerShell side

- Node.js 18+
- Rust toolchain
- `npm install`
- PowerShell

The repository already contains local copies of:

- `Anchor CLI`
- `Solana CLI 1.18.26`

### WSL side

- Ubuntu under WSL2
- `solana-test-validator` available in WSL `PATH`

The test runner starts the validator inside WSL and executes the TypeScript integration suites from Windows PowerShell.
If WSL is unavailable in the current PowerShell session, the script now fails early with an explicit preflight error instead of continuing into misleading RPC failures.

## Build

From PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\build-local.ps1
```

Equivalent `npm` command:

```powershell
npm run build:local
```

## Run Tests

Run the full suite from PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\run-tests-wsl.ps1
```

Run a single suite:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\run-tests-wsl.ps1 -TestFiles tests/4_marketplace.ts
```

Build first, then run tests:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\run-tests-wsl.ps1 -Build
```

Equivalent `npm` command:

```powershell
npm test
```

Equivalent Anchor command:

```powershell
.\tools\anchor.exe run test
```

Both commands delegate to the same stable test runner through `scripts/run-tests.cjs`.

## Local Interaction Flow

The tests already serve as executable interaction examples. The normal local sequence is:

1. initialize game config and create resource mints
2. initialize `MagicToken`
3. register player
4. search resources
5. craft an NFT
6. list NFT on marketplace
7. delist or buy item

## Deploy to Devnet

The repository is prepared for deployment with the fixed program IDs above. To deploy from PowerShell:

```powershell
$env:HOME = $env:USERPROFILE
$env:PATH = ".\tools\solana-install\releases\1.18.26\solana-release\bin;$env:PATH"
solana config set --url https://api.devnet.solana.com
anchor deploy --provider.cluster devnet
```

Verify deployed addresses:

```powershell
anchor keys list
```

## Notes

- Resource tokens use `Token-2022`.
- NFT mint and burn access is enforced through PDA and signer checks plus CPI-only flows.
- Marketplace sale burns the sold NFT and mints `MagicToken` to the seller.
- The `testing` feature short-circuits the Metaplex-heavy paths that are unnecessary for deterministic local tests.
