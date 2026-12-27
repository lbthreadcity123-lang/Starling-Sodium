fn vein_miner_page(game: &mut crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    if mod_id == crate::game::vein_miner::ID {
        buttons.extend(game.vein_miner_settings());
    }
}
