pub fn get_item_price(item_type: u8) -> Option<u64> {
    match item_type {
        0 => Some(100),
        1 => Some(200),
        2 => Some(300),
        3 => Some(400),
        _ => None,
    }
}