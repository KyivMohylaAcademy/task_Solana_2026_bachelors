/**
 * Test suite entry point for the Anchor / Solana integration tests.
 *
 * Side-effect imports pull in each test file in **dependency order**: later suites
 * assume earlier ones have run (e.g. authority PDAs and mints exist before
 * marketplace or crafting tests). Each module registers its own `describe()` blocks
 * with the test runner.
 *
 * **Shared state:** Mutations in `tests/shared_state.ts` persist across imports in
 * this single process, so PDAs, mint keypairs, and the player keypair set in early
 * tests are visible to later tests. Keep import order aligned with that flow.
 */

// Resource manager: authority + mints (foundation for other programs).
import "./cases/resource_manager/initialize_authority.test";
import "./cases/resource_manager/create_resource_mint.test";
import "./cases/resource_manager/mint_burn.test";
// Magic token program.
import "./cases/magic_token/initialize.test";
import "./cases/magic_token/mint.test";
// Item NFT program.
import "./cases/item_nft/initialize.test";
import "./cases/item_nft/create_burn_item.test";
// Search, marketplace, crafting, and end-to-end loop.
import "./cases/search/search.test";
import "./cases/marketplace/marketplace.test";
import "./cases/crafting/craft_item.test";
import "./cases/integration/full_game_loop.test";
