fn dynamic_lights_click(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    if mod_id == crate::game::dynamic_lights::ID {
        game.dynamic_lights_settings_click(button);
    }
}
