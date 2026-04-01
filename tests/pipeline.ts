import { runSearchTests } from "./cases/search/search.spec";
import { runResourceManagerTests } from "./cases/resource_manager/resource_manager.spec";
import { runCraftingTests } from "./cases/crafting/crafting.spec";
import { runFullFlowTests } from "./cases/integration/full_flow.spec";
import { runMagicTokenTests } from "./cases/magic_token/magic_token.spec";
import { runMarketplaceTests } from "./cases/marketplace/marketplace.spec";

describe("kozatskyi biznes pipeline", () => {
  runSearchTests();
  runResourceManagerTests();
  runCraftingTests();
  runMarketplaceTests();
  runMagicTokenTests();
  runFullFlowTests();
});