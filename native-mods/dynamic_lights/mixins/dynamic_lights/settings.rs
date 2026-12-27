fn dynamic_lights_page(game: &mut crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    if mod_id == crate::game::dynamic_lights::ID {
        buttons.extend(game.dynamic_lights_settings());
    }
}
