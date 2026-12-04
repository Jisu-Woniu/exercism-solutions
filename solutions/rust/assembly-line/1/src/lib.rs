// This stub file contains items that aren't used yet; feel free to remove this module attribute
// to enable stricter warnings.

pub fn production_rate_per_hour(speed: u8) -> f64 {
    (221 * speed as u32) as f64
        * (match speed {
            s if s <= 4 => 1.0,
            s if s <= 8 => 0.9,
            _ => 0.77,
        })
}

pub fn working_items_per_minute(speed: u8) -> u32 {
    production_rate_per_hour(speed) as u32 / 60
}
