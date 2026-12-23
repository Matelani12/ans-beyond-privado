// Draws the Actions & Stuff screen when it is open.
fn ans_beyond_menu_draw(
    game: &crate::game::Game<'_>,
    batch: &mut sunrise_client::hud::HudBatch,
    screen: &::mod_api::ScreenView<'_>,
) {
    crate::game::ans_beyond::menu_draw(game, batch, screen);
}
