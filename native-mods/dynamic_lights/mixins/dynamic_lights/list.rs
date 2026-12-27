fn dynamic_lights_listed(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    use crate::game::dynamic_lights as dl;
    mods.push(crate::game::native_hooks::NativeMod {
        id: dl::ID.into(),
        title: format!("Dynamic Lights {}", dl::VERSION),
        description: dl::DESCRIPTION.into(),
        keys: Vec::new(),
    });
}
