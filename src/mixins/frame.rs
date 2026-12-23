// Once a frame: forgets mobs out of view and plays the animations' sounds.
fn ans_beyond_frame(game: &mut crate::game::ClientGame<'_>) {
    crate::game::client_side::native_block_entity_draw::ans_beyond::frame(game);
}
