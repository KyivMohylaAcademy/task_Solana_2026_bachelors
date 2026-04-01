//! Constants for the Crafting program: recipes, item names, and symbols.

/// Crafting recipes for each item type (0–3).
/// Each recipe is an array of 6 quantities: `[WOOD, IRON, GOLD, LEATHER, STONE, DIAMOND]`.
/// A value of 0 means that resource is not required for the recipe.
/// Only non-zero entries are passed via `remaining_accounts` during crafting.
pub const RECIPES: [[u64; 6]; 4] = [
    [1, 3, 0, 1, 0, 0], // 0: Cossack Saber  — 1 Wood + 3 Iron + 1 Leather
    [2, 0, 1, 0, 0, 1], // 1: Elder's Staff   — 2 Wood + 1 Gold + 1 Diamond
    [0, 2, 1, 4, 0, 0], // 2: Charakternyk Armor — 2 Iron + 1 Gold + 4 Leather
    [0, 4, 2, 0, 0, 2], // 3: Battle Bracelet — 4 Iron + 2 Gold + 2 Diamond
];

/// Names for crafted items.
pub const ITEM_NAMES: [&str; 4] = [
    "Cossack Saber",
    "Elder's Staff",
    "Charakternyk Armor",
    "Battle Bracelet",
];

/// Ticker symbols for crafted item NFTs (used in Metaplex metadata).
pub const ITEM_SYMBOLS: [&str; 4] = ["SABER", "STAFF", "ARMOR", "BRACELET"];
