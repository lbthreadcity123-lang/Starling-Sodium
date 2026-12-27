// Pure Vein Miner rules: no game internals here.
// Injected as `crate::game::vein_miner`.
use std::collections::{HashSet, VecDeque};

pub const ID: &str = "vein_miner";
pub const VERSION: &str = "0.1.0";
pub const DESCRIPTION: &str = "Hold Middle Mouse Button on an ore or log to mine the whole vein. \
     Releasing resets progress; consumes tool durability in Survival.";

pub const ORE_CAP_SETTING: &str = "ore-cap";
pub const LOG_CAP_SETTING: &str = "log-cap";

pub const ORE_CAPS: [usize; 3] = [16, 32, 48];
pub const LOG_CAPS: [usize; 3] = [32, 64, 96];

pub fn short(name: &str) -> &str {
    name.strip_prefix("minecraft:").unwrap_or(name)
}

/// Vanilla and common modded ores.
pub fn is_ore(name: &str) -> bool {
    let s = short(name);
    s.ends_with("_ore") || s == "ancient_debris"
}

/// Vanilla logs, woods, stems and hyphae (including stripped variants).
pub fn is_wood(name: &str) -> bool {
    let s = short(name);
    s.ends_with("_log")
        || s.ends_with("_wood")
        || s.ends_with("_stem")
        || s.ends_with("_hyphae")
}

/// Returns the vein size limit for an eligible block, or `None` for non-vein blocks.
pub fn vein_cap(name: &str, ore_cap: usize, log_cap: usize) -> Option<usize> {
    if is_ore(name) {
        Some(ore_cap)
    } else if is_wood(name) {
        Some(log_cap)
    } else {
        None
    }
}

/// Approximate break duration in ticks (20 ticks/sec) scaled lightly for mobile feel.
/// Returns `None` for non-eligible blocks.
pub fn base_break_ticks(name: &str) -> Option<f32> {
    let s = short(name);
    if s == "ancient_debris" {
        Some(60.0)
    } else if s.starts_with("deepslate_") && s.ends_with("_ore") {
        Some(36.0)
    } else if is_ore(s) {
        Some(24.0)
    } else if is_wood(s) {
        Some(22.0)
    } else {
        None
    }
}

/// Rough tool speed multiplier based on held item id.
pub fn tool_speed_multiplier(block_name: &str, tool_id: Option<&str>) -> f32 {
    let Some(tool) = tool_id.map(short) else {
        return 0.45;
    };
    if is_ore(block_name) {
        if tool.ends_with("_pickaxe") {
            return match tool {
                "netherite_pickaxe" => 2.2,
                "diamond_pickaxe" => 2.0,
                "iron_pickaxe" => 1.5,
                "golden_pickaxe" => 2.4,
                "stone_pickaxe" => 1.1,
                _ => 0.85,
            };
        }
        return 0.45;
    }
    if is_wood(block_name) {
        if tool.ends_with("_axe") {
            return match tool {
                "netherite_axe" => 2.2,
                "diamond_axe" => 2.0,
                "iron_axe" => 1.5,
                "golden_axe" => 2.4,
                "stone_axe" => 1.1,
                _ => 0.85,
            };
        }
        return 0.6;
    }
    1.0
}

pub fn parse_cap(setting: Option<&str>, allowed: &[usize], default: usize) -> usize {
    setting
        .and_then(|s| s.trim().parse::<usize>().ok())
        .filter(|v| allowed.contains(v))
        .unwrap_or(default)
}

pub fn next_cap(current: usize, allowed: &[usize]) -> usize {
    let idx = allowed.iter().position(|v| *v == current).unwrap_or(0);
    allowed[(idx + 1) % allowed.len()]
}

/// Bounded 26-neighbor BFS starting from `start`.
/// Always returns `start` first (when `cap >= 1`), followed by connected matching blocks.
pub fn collect_vein<F>(start: [i32; 3], cap: usize, mut matches: F) -> Vec<[i32; 3]>
where
    F: FnMut([i32; 3]) -> bool,
{
    if cap == 0 {
        return Vec::new();
    }
    let mut visited = HashSet::with_capacity(cap.min(64));
    let mut queue = VecDeque::with_capacity(cap.min(64));
    let mut out = Vec::with_capacity(cap.min(64));

    visited.insert(start);
    queue.push_back(start);
    out.push(start);

    while let Some([x, y, z]) = queue.pop_front() {
        if out.len() >= cap {
            break;
        }
        for dy in -1..=1 {
            for dx in -1..=1 {
                for dz in -1..=1 {
                    if dx == 0 && dy == 0 && dz == 0 {
                        continue;
                    }
                    let next = [x + dx, y + dy, z + dz];
                    if visited.contains(&next) {
                        continue;
                    }
                    visited.insert(next);
                    if matches(next) {
                        out.push(next);
                        if out.len() >= cap {
                            return out;
                        }
                        queue.push_back(next);
                    }
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_ores_and_logs() {
        assert!(is_ore("minecraft:iron_ore"));
        assert!(is_ore("minecraft:deepslate_diamond_ore"));
        assert!(is_ore("minecraft:ancient_debris"));
        assert!(!is_ore("minecraft:stone"));
        assert!(is_wood("minecraft:oak_log"));
        assert!(is_wood("minecraft:stripped_spruce_wood"));
        assert!(is_wood("minecraft:crimson_stem"));
        assert!(!is_wood("minecraft:oak_planks"));
    }

    #[test]
    fn bfs_respects_cap_and_diagonals() {
        let cluster: HashSet<[i32; 3]> =
            [[0, 0, 0], [1, 1, 0], [2, 1, 1], [3, 1, 1]].into_iter().collect();
        let vein = collect_vein([0, 0, 0], 3, |p| cluster.contains(&p));
        assert_eq!(vein.len(), 3);
        assert_eq!(vein[0], [0, 0, 0]);
        assert!(vein.contains(&[1, 1, 0]));
        assert!(vein.contains(&[2, 1, 1]));
    }
}
