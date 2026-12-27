// Vein Miner adapter for Starling's world state.
// Injected as `crate::game::vein_miner_native`.
// Holds Middle Mouse Button to mine ores/logs with break progress; releasing resets progress.
// Breaks connected same-type blocks via `destroy_block` and deducts tool durability in Survival.
use super::Game;
use super::vein_miner as vm;
use std::sync::Mutex;
use sunrise_client::command::args::GameMode;
use sunrise_core::position::BlockPos;
use winit::event::MouseButton;

#[derive(Default)]
struct VmState {
    target: Option<[i32; 3]>,
    target_state: u32,
    selected_slot: usize,
    progress: f32,
}

static STATE: Mutex<VmState> = Mutex::new(VmState {
    target: None,
    target_state: 0,
    selected_slot: 0,
    progress: 0.0,
});

impl Game<'_> {
    pub(super) fn vein_miner_tick(&mut self) {
        if self.remote.is_some()
            || self.player.is_none()
            || self.spectator()
            || !self.native_on(vm::ID)
        {
            Self::vm_reset();
            return;
        }
        if !matches!(self.mode, GameMode::Survival | GameMode::Creative) {
            Self::vm_reset();
            return;
        }

        // Only active while Middle Mouse Button is held down.
        let holding_middle = self.client.physical_buttons.contains(&MouseButton::Middle);
        if !holding_middle {
            Self::vm_reset();
            return;
        }

        let Some(hit) = self.pick() else {
            Self::vm_reset();
            return;
        };
        let pos = hit.pos;
        if !self.vm_in_bounds(pos) {
            Self::vm_reset();
            return;
        }

        let state_id = self.world.block(pos[0], pos[1], pos[2]);
        if self.world.is_air(state_id) {
            Self::vm_reset();
            return;
        }

        let Some(block_name) = self
            .pack
            .assets
            .registry
            .state(state_id)
            .map(|s| s.name.to_string())
        else {
            Self::vm_reset();
            return;
        };

        let Some(base_ticks) = vm::base_break_ticks(&block_name) else {
            Self::vm_reset();
            return;
        };

        let slot = self.selected;
        let tool_id = self
            .inventory
            .get(slot)
            .and_then(Option::as_ref)
            .map(|s| s.item.to_string());
        let speed = vm::tool_speed_multiplier(&block_name, tool_id.as_deref());
        let needed = if self.creative {
            1.0
        } else {
            (base_ticks / speed).max(2.0)
        };

        // Advance break progress; reset immediately if target block or tool slot changed.
        let finished = {
            let Ok(mut st) = STATE.lock() else {
                return;
            };
            if st.target != Some(pos)
                || st.target_state != state_id
                || st.selected_slot != slot
            {
                st.target = Some(pos);
                st.target_state = state_id;
                st.selected_slot = slot;
                st.progress = 1.0;
            } else {
                st.progress += 1.0;
            }
            if st.progress >= needed {
                st.progress = 0.0;
                st.target = None;
                true
            } else {
                false
            }
        };

        if !finished {
            return;
        }

        let ore_cap = vm::parse_cap(
            self.native_setting(vm::ID, vm::ORE_CAP_SETTING).as_deref(),
            &vm::ORE_CAPS,
            32,
        );
        let log_cap = vm::parse_cap(
            self.native_setting(vm::ID, vm::LOG_CAP_SETTING).as_deref(),
            &vm::LOG_CAPS,
            64,
        );
        let Some(cap) = vm::vein_cap(&block_name, ore_cap, log_cap) else {
            return;
        };

        let vein = vm::collect_vein(pos, cap, |p| {
            if !self.vm_in_bounds(p) {
                return false;
            }
            let s = self.world.block(p[0], p[1], p[2]);
            s == state_id
        });

        let drop = !self.creative;
        let mut broken_count: u32 = 0;

        for p in vein {
            // Stop breaking if the held tool broke during this vein in Survival.
            if !self.creative && broken_count > 0 && self.vm_tool_broken(slot) {
                break;
            }
            let at = BlockPos::new(p[0], p[1], p[2]);
            let ok = self.with_level(|b, level, ticks| b.destroy_block(level, ticks, at, drop));
            if ok {
                broken_count += 1;
                if !self.creative {
                    self.vm_damage_tool(slot, 1);
                }
            }
        }

        if broken_count > 0 {
            self.swing_arm();
            let _ = self.process_level_events();
        }
    }

    fn vm_reset() {
        if let Ok(mut st) = STATE.lock() {
            if st.target.is_some() || st.progress != 0.0 {
                st.target = None;
                st.target_state = 0;
                st.progress = 0.0;
            }
        }
    }

    fn vm_in_bounds(&self, pos: [i32; 3]) -> bool {
        let layout = self.world.layout();
        pos[1] >= layout.min_y()
            && pos[1] < layout.max_y()
            && self.world.loaded(pos[0], pos[2])
    }

    /// Returns true if the tool in `slot` has been consumed/emptied.
    fn vm_tool_broken(&self, slot: usize) -> bool {
        self.inventory.get(slot).and_then(Option::as_ref).is_none()
    }

    /// Deducts `amount` durability from the held damageable item in `slot`.
    /// Removes the item when `damage >= max_damage`.
    fn vm_damage_tool(&mut self, slot: usize, amount: i32) {
        let max_damage = self
            .inventory
            .get(slot)
            .and_then(Option::as_ref)
            .and_then(|stack| {
                let id = stack.item.as_ref();
                self.pack
                    .items
                    .get(id)
                    .and_then(|info| info.max_damage)
            });
        let Some(max_d) = max_damage.filter(|&d| d > 0) else {
            return;
        };
        if let Some(Some(stack)) = self.inventory.get_mut(slot) {
            let next = stack.damage.saturating_add(amount);
            if next >= max_d {
                self.inventory[slot] = None;
            } else {
                stack.damage = next;
            }
        }
    }

    pub(super) fn vein_miner_settings(&self) -> Vec<String> {
        let ore_cap = vm::parse_cap(
            self.native_setting(vm::ID, vm::ORE_CAP_SETTING).as_deref(),
            &vm::ORE_CAPS,
            32,
        );
        let log_cap = vm::parse_cap(
            self.native_setting(vm::ID, vm::LOG_CAP_SETTING).as_deref(),
            &vm::LOG_CAPS,
            64,
        );
        vec![
            format!("Ore vein limit: {ore_cap}"),
            format!("Log vein limit: {log_cap}"),
        ]
    }

    pub(super) fn vein_miner_settings_click(&self, button: usize) {
        match button {
            0 => {
                let cur = vm::parse_cap(
                    self.native_setting(vm::ID, vm::ORE_CAP_SETTING).as_deref(),
                    &vm::ORE_CAPS,
                    32,
                );
                self.native_set_setting(
                    vm::ID,
                    vm::ORE_CAP_SETTING,
                    &vm::next_cap(cur, &vm::ORE_CAPS).to_string(),
                );
            }
            1 => {
                let cur = vm::parse_cap(
                    self.native_setting(vm::ID, vm::LOG_CAP_SETTING).as_deref(),
                    &vm::LOG_CAPS,
                    64,
                );
                self.native_set_setting(
                    vm::ID,
                    vm::LOG_CAP_SETTING,
                    &vm::next_cap(cur, &vm::LOG_CAPS).to_string(),
                );
            }
            _ => {}
        }
    }
}
