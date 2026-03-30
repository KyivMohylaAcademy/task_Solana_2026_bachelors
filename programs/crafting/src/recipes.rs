/// Рецепти предметів у порядку
/// `Saber`, `Staff`, `Armor`, `Bracelet`.
/// Кожен рецепт задано як масив у порядку
/// `[WOOD, IRON, GOLD, LEATHER, STONE, DIAMOND]`.
pub const RECIPES: [[u64; 6]; 4] = [
    [1, 3, 0, 1, 0, 0],
    [2, 0, 1, 0, 0, 1],
    [0, 2, 1, 4, 0, 0],
    [0, 4, 2, 0, 0, 2],
];

/// Кількість підтримуваних рецептів.
pub const RECIPE_COUNT: usize = 4;
