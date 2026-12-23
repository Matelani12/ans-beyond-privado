// Where the held item the game draws itself starts, for its outline.
fn ans_beyond_item_start(out: &Vec<Vertex>) {
    crate::game::client_side::native_block_entity_draw::ans_beyond::held_item_start(out.len());
}
