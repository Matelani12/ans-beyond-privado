// Draws the Actions & Stuff screen when it is open.
fn ans_beyond_menu_draw(
    game: &crate::game::ClientGame<'_>,
    batch: &mut sunrise_client::hud::HudBatch,
    screen: &::mod_api::ScreenView<'_>,
) {
    crate::game::client_side::native_block_entity_draw::ans_beyond::menu_draw(game, batch, screen);
}
