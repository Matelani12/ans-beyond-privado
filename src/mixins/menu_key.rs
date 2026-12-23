// The menu key (`menu_key` in ans_beyond.txt, K) opens the Actions & Stuff screen.
fn ans_beyond_menu_key(game: &mut crate::game::ClientGame<'_>, key: &str, action: ::mod_api::KeyAction) {
    crate::game::client_side::native_block_entity_draw::ans_beyond::menu_key(game, key, action == ::mod_api::KeyAction::Press);
}
