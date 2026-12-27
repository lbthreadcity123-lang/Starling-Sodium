// Pure Dynamic Lights rules: no game internals here.
// Injected as `crate::game::dynamic_lights`.

pub const ID: &str = "dynamic_lights";
pub const VERSION: &str = "0.1.0";
pub const DESCRIPTION: &str = "Held torches, lanterns and glowing items in either hand emit light. \
     Throttled every 4 ticks for smooth Android FPS.";

/// Check player hands every 4 ticks (5 updates/sec).
pub const TICK_INTERVAL: u32 = 4;

/// Setting key controlling offhand support (`on`, `off`).
pub const OFFHAND_SETTING: &str = "offhand";

/// Offhand light is on unless explicitly set to `off`.
pub fn offhand_on(setting: Option<&str>) -> bool {
    setting.map(str::trim) != Some("off")
}

/// Vanilla light emission levels (0..=15) for common held items.
pub fn item_light_level(id: &str) -> u8 {
    let short = id.strip_prefix("minecraft:").unwrap_or(id);
    match short {
        "lantern"
        | "glowstone"
        | "shroomlight"
        | "sea_lantern"
        | "jack_o_lantern"
        | "end_rod"
        | "lava_bucket"
        | "beacon"
        | "conduit"
        | "ochre_froglight"
        | "verdant_froglight"
        | "pearlescent_froglight" => 15,
        "torch" | "campfire" | "glow_berries" => 14,
        "soul_torch" | "soul_lantern" | "soul_campfire" | "crying_obsidian" => 10,
        "redstone_torch" | "glow_lichen" => 7,
        _ => 0,
    }
}

/// Strongest light across main hand and optional offhand.
pub fn max_dual_hand_light(main_id: Option<&str>, off_id: Option<&str>) -> u8 {
    let m = main_id.map_or(0, item_light_level);
    let o = off_id.map_or(0, item_light_level);
    m.max(o)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_sources_and_max_hand() {
        assert_eq!(item_light_level("minecraft:lantern"), 15);
        assert_eq!(item_light_level("torch"), 14);
        assert_eq!(item_light_level("minecraft:soul_torch"), 10);
        assert_eq!(item_light_level("minecraft:redstone_torch"), 7);
        assert_eq!(item_light_level("minecraft:stone"), 0);
        assert_eq!(max_dual_hand_light(Some("minecraft:stone"), Some("minecraft:torch")), 14);
        assert_eq!(max_dual_hand_light(Some("minecraft:torch"), Some("minecraft:lantern")), 15);
    }
}
