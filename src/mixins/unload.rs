fn baritone_unload(game: &crate::game::Game<'_>, x: i32, z: i32, level_stays: bool) {
    if level_stays && game.on(crate::game::baritone::ID) {
        if let Some(chunk) = game.world.chunks.get(&(x, z)) {
            crate::game::baritone_unload::push(x, z, chunk.clone());
        }
    }
}
