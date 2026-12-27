fn vein_miner_listed(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    use crate::game::vein_miner as vm;
    mods.push(crate::game::native_hooks::NativeMod {
        id: vm::ID.into(),
        title: format!("Vein Miner {}", vm::VERSION),
        description: vm::DESCRIPTION.into(),
        keys: Vec::new(),
    });
}
