// The outline of an enchanted held item the game drew itself.
fn ans_beyond_item_end(game: &crate::game::ClientGame<'_>, out: &mut Vec<Vertex>, value: ()) {
    crate::game::client_side::native_block_entity_draw::ans_beyond::held_item_end(game, out);
    value
}
