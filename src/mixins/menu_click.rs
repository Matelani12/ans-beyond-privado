// A click on the Actions & Stuff screen.
fn ans_beyond_menu_click(
    game: &crate::game::ClientGame<'_>,
    screen: &::mod_api::ScreenView<'_>,
    button: i32,
    canceled: &mut bool,
) {
    crate::game::client_side::native_block_entity_draw::ans_beyond::menu_click(game, button, screen.mouse, canceled);
}
