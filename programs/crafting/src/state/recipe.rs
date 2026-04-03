use anchor_lang::prelude::*;
use game_common::{ItemType, ResourceType};

use crate::errors::CraftingError;

/// Builds the exact resource burn amounts required by the official crafting recipe.
pub fn build_burn_plan(
    item_type: ItemType,
    balances: [u64; game_common::RESOURCE_COUNT],
) -> Result<[u64; game_common::RESOURCE_COUNT]> {
    let mut burns = [0u64; game_common::RESOURCE_COUNT];

    match item_type {
        ItemType::Saber => {
            require!(balances[ResourceType::Iron as usize] >= 3, CraftingError::InsufficientResources);
            require!(
                balances[ResourceType::Wood as usize] >= 1,
                CraftingError::InsufficientResources
            );
            require!(
                balances[ResourceType::Leather as usize] >= 1,
                CraftingError::InsufficientResources
            );
            burns[ResourceType::Iron as usize] = 3;
            burns[ResourceType::Wood as usize] = 1;
            burns[ResourceType::Leather as usize] = 1;
        }
        ItemType::Staff => {
            require!(balances[ResourceType::Wood as usize] >= 2, CraftingError::InsufficientResources);
            require!(
                balances[ResourceType::Gold as usize] >= 1,
                CraftingError::InsufficientResources
            );
            require!(
                balances[ResourceType::Diamond as usize] >= 1,
                CraftingError::InsufficientResources
            );
            burns[ResourceType::Wood as usize] = 2;
            burns[ResourceType::Gold as usize] = 1;
            burns[ResourceType::Diamond as usize] = 1;
        }
        ItemType::Armor => {
            require!(balances[ResourceType::Iron as usize] >= 2, CraftingError::InsufficientResources);
            require!(
                balances[ResourceType::Leather as usize] >= 4,
                CraftingError::InsufficientResources
            );
            require!(
                balances[ResourceType::Gold as usize] >= 1,
                CraftingError::InsufficientResources
            );
            burns[ResourceType::Iron as usize] = 2;
            burns[ResourceType::Leather as usize] = 4;
            burns[ResourceType::Gold as usize] = 1;
        }
        ItemType::Bracelet => {
            require!(balances[ResourceType::Iron as usize] >= 4, CraftingError::InsufficientResources);
            require!(balances[ResourceType::Gold as usize] >= 2, CraftingError::InsufficientResources);
            require!(
                balances[ResourceType::Diamond as usize] >= 2,
                CraftingError::InsufficientResources
            );
            burns[ResourceType::Iron as usize] = 4;
            burns[ResourceType::Gold as usize] = 2;
            burns[ResourceType::Diamond as usize] = 2;
        }
    }

    Ok(burns)
}
