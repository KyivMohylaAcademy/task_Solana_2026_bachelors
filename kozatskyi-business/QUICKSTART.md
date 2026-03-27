# Quickstart

## Local run

1. Start the local validator:

   ```bash
   yarn localnet
   ```

2. In another terminal, initialize the game:

   ```bash
   yarn script:initialize-game
   ```

3. Initialize the current wallet as a player:

   ```bash
   yarn script:init-player
   ```

4. Run one search:

   ```bash
   yarn script:search
   ```

5. Craft an item:

   ```bash
   yarn script:craft --item 0
   ```

6. Sell a crafted NFT:
   ```bash
   yarn script:sell-item --mint <ITEM_MINT>
   ```

## Full local demo

Run the whole local flow in one command:

```bash
yarn script:demo-flow --item 0
```

This command:

- initializes the game if needed
- gathers recipe resources using temporary searcher wallets
- crafts the selected item NFT
- sells it for MagicToken

## Validation

```bash
yarn tsc --noEmit
NO_DNA=1 anchor test
```

## Notes

- Default RPC: `http://127.0.0.1:8899`
- Default wallet: `~/.config/solana/id.json`
- You can override both with `--url` and `--wallet`
