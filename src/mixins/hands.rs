// First person: Actions & Beyond's arms replace vanilla's in the hand pass. `Vertex` is the type
// `hand_geometry`'s file imports.
fn ans_beyond_hands(
    game: &mut crate::game::ClientGame<'_>,
    alpha: f64,
    value: (Vec<Vertex>, Vec<(u32, i32)>),
) -> (Vec<Vertex>, Vec<(u32, i32)>) {
    crate::game::client_side::native_block_entity_draw::ans_beyond::first_person(game, alpha, value)
}
