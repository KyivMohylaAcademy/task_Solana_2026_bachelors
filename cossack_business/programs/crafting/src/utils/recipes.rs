use anchor_lang::prelude::*;
use crate::errors::CraftingError;

/// Returns the resource consumption recipe for the given item type.
/// Each entry in the array maps to a resource slot quantity to burn.
///
/// Index mapping:
///   [wood, iron, cloth, stone, crystal, essence]
pub fn recipe_for(item_type: u8) -> Result<[u64; 6]> {
    match item_type {
        0 => Ok([1, 3, 0, 1, 0, 0]), // Shablya Kozaka  - Sabre
        1 => Ok([2, 0, 1, 0, 0, 1]), // Posokh Starishyny - Staff
        2 => Ok([0, 2, 1, 4, 0, 0]), // Bronya Kharakternyka - Armor
        3 => Ok([0, 4, 2, 0, 0, 2]), // Boyovyi Braslet  - Bracer
        _ => err!(CraftingError::InvalidItemType),
    }
}

/// Returns the (name, symbol) metadata label for the given item type.
pub fn item_label(item_type: u8) -> Result<(String, String)> {
    match item_type {
        0 => Ok(("Shablya Kozaka".to_string(),      "SABRE".to_string())),
        1 => Ok(("Posokh Starishyny".to_string(),   "STAFF".to_string())),
        2 => Ok(("Bronya Kharakternyka".to_string(), "ARMOR".to_string())),
        3 => Ok(("Boyovyi Braslet".to_string(),      "BRACE".to_string())),
        _ => err!(CraftingError::InvalidItemType),
    }
}