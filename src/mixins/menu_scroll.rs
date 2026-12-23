// The mouse wheel on the Actions & Stuff screen.
fn ans_beyond_menu_scroll(game: &crate::game::ClientGame<'_>, scroll: [f64; 2], canceled: &mut bool) {
    crate::game::client_side::native_block_entity_draw::ans_beyond::menu_scroll(game, scroll, canceled);
}
