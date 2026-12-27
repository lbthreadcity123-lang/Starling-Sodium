fn vein_miner_click(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    if mod_id == crate::game::vein_miner::ID {
        game.vein_miner_settings_click(button);
    }
}
