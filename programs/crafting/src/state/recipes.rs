use crate::constants::item_types::*;

/// Resource order:
/// 0wood
/// 1 = iron
/// 2 = gold
/// 3 = leat
/// 4 = ston
/// 5 = diam
pub fn get_recipe(item_type: u8) -> Option<[u64; 6]> {
    match item_type {
        // Шабля козака = 3 iron + 1 WOOD + 1 leat
        SABRE => Some([1, 3, 0, 1, 0, 0]),

        // Посох старійшини = 2 wood + 1 gold + 1 diam
        STAFF => Some([2, 0, 1, 0, 0, 1]),

        // Броня характерника = 4 leat + 2 iron + 1 gold
        ARMOR => Some([0, 2, 1, 4, 0, 0]),

        // Бойовий браслет = 4 iron + 2 gold + 2 diam
        BRACELET => Some([0, 4, 2, 0, 0, 2]),

        _ => None,
    }
}