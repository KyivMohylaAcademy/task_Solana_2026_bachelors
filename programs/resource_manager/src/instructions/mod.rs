/// Інструкція спалення базових ресурсів.
pub mod burn_resource;
/// Інструкції ініціалізації конфігурації гри та mint-акаунтів ресурсів.
pub mod initialize;
/// Інструкція мінту базових ресурсів.
pub mod mint_resource;

pub use burn_resource::*;
pub use initialize::*;
pub use mint_resource::*;
