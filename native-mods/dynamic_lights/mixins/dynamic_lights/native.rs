// Dynamic Lights adapter for Starling's world state.
// Injected as `crate::game::dynamic_lights_native`.
use super::Game;
use super::dynamic_lights as dl;
use std::collections::BTreeMap;
use std::sync::Mutex;
use sunrise_core::position::BlockPos;
use sunrise_world::chunk::BlockState;
use sunrise_world::level::flags;

#[derive(Clone, Copy, PartialEq, Eq)]
struct LightSlot {
    pos: [i32; 3],
    power: u8,
}

struct DlState {
    tick: u32,
    active: Option<LightSlot>,
}

static STATE: Mutex<DlState> = Mutex::new(DlState {
    tick: 0,
    active: None,
});

impl Game<'_> {
    /// Called every client tick; throttled by `dl::TICK_INTERVAL`.
    pub(super) fn dynamic_lights_tick(&mut self) {
        if self.remote.is_some() || self.player.is_none() {
            return;
        }

        // Throttle before touching world/inventory.
        let (should_run, prev) = {
            let Ok(mut st) = STATE.lock() else {
                return;
            };
            st.tick = st.tick.wrapping_add(1);
            (st.tick % dl::TICK_INTERVAL == 0, st.active)
        };
        if !should_run {
            return;
        }

        let enabled = self.native_on(dl::ID);
        let desired_power = if enabled { self.dl_held_light() } else { 0 };

        let target = if desired_power > 0 {
            self.dl_base_pos().and_then(|base| {
                self.dl_pick_pos(base, prev.map(|s| s.pos)).map(|pos| LightSlot {
                    pos,
                    power: desired_power,
                })
            })
        } else {
            None
        };

        // Fast path: nothing changed, zero world writes.
        if prev == target {
            return;
        }

        // Clear previous light block only if it is still minecraft:light.
        if let Some(old) = prev {
            if Some(old.pos) != target.map(|s| s.pos) {
                self.dl_clear_if_light(old.pos);
            }
        }

        // Place or update the new light block.
        let new_active = if let Some(slot) = target {
            if self.dl_set_light(slot.pos, slot.power) {
                Some(slot)
            } else {
                None
            }
        } else {
            None
        };

        if let Ok(mut st) = STATE.lock() {
            st.active = new_active;
        }
    }

    /// Reads both main hand and offhand (slot 40 in standard player inventory).
    fn dl_held_light(&self) -> u8 {
        let main_id = self
            .inventory
            .get(self.selected)
            .and_then(Option::as_ref)
            .map(|stack| stack.item.as_ref());
        let off_enabled = dl::offhand_on(
            self.native_setting(dl::ID, dl::OFFHAND_SETTING).as_deref(),
        );
        let off_id = if off_enabled {
            self.inventory
                .get(40)
                .and_then(Option::as_ref)
                .map(|stack| stack.item.as_ref())
        } else {
            None
        };
        dl::max_dual_hand_light(main_id, off_id)
    }

    fn dl_base_pos(&self) -> Option<[i32; 3]> {
        let eye = self.eye_position()?;
        Some([
            eye[0].floor() as i32,
            (eye[1] - 1.0).floor() as i32,
            eye[2].floor() as i32,
        ])
    }

    fn dl_pick_pos(&self, base: [i32; 3], prev_pos: Option<[i32; 3]>) -> Option<[i32; 3]> {
        let layout = self.world.layout();
        for pos in [base, [base[0], base[1] + 1, base[2]]] {
            if pos[1] < layout.min_y() || pos[1] >= layout.max_y() {
                continue;
            }
            if !self.world.loaded(pos[0], pos[2]) {
                continue;
            }
            if prev_pos == Some(pos) {
                return Some(pos);
            }
            let state = self.world.block(pos[0], pos[1], pos[2]);
            if self.world.is_air(state) {
                return Some(pos);
            }
        }
        None
    }

    fn dl_clear_if_light(&mut self, pos: [i32; 3]) {
        let state = self.world.block(pos[0], pos[1], pos[2]);
        let registry = self.pack.assets.registry;
        let is_light = registry
            .state(state)
            .is_some_and(|s| s.name.as_ref() == "minecraft:light");
        if !is_light {
            return;
        }
        let air = BlockState {
            name: "minecraft:air".into(),
            properties: BTreeMap::new().into(),
        };
        let Some(air_id) = registry.id(&air) else {
            return;
        };
        let at = BlockPos::new(pos[0], pos[1], pos[2]);
        let _ = self.with_level(|b, level, ticks| {
            b.set_block(level, ticks, at, air_id, flags::UPDATE_ALL)
        });
    }

    fn dl_set_light(&mut self, pos: [i32; 3], power: u8) -> bool {
        let mut props = BTreeMap::new();
        props.insert("level".to_owned(), power.min(15).to_string());
        let candidate = BlockState {
            name: "minecraft:light".into(),
            properties: props.into(),
        };
        let registry = self.pack.assets.registry;
        let Some(light_id) = registry.id(&candidate) else {
            return false;
        };
        let at = BlockPos::new(pos[0], pos[1], pos[2]);
        self.with_level(|b, level, ticks| {
            b.set_block(level, ticks, at, light_id, flags::UPDATE_ALL)
        })
    }

    pub(super) fn dynamic_lights_settings(&self) -> Vec<String> {
        let off = dl::offhand_on(
            self.native_setting(dl::ID, dl::OFFHAND_SETTING).as_deref(),
        );
        vec![format!(
            "Offhand emits light: {}",
            if off { "ON" } else { "OFF" }
        )]
    }

    pub(super) fn dynamic_lights_settings_click(&self, button: usize) {
        if button == 0 {
            let on = dl::offhand_on(
                self.native_setting(dl::ID, dl::OFFHAND_SETTING).as_deref(),
            );
            self.native_set_setting(
                dl::ID,
                dl::OFFHAND_SETTING,
                if on { "off" } else { "on" },
            );
        }
    }
}
