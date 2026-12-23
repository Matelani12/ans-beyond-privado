// Draws a player with Actions & Beyond's player model and its own skin.
fn ans_beyond_player(
    game: &crate::game::ClientGame<'_>,
    player: &crate::game::MobRender<'_>,
    who: &crate::game::PlayerRender<'_>,
    draw: &mut crate::game::BlockEntityDraw,
    canceled: &mut bool,
) {
    crate::game::client_side::native_block_entity_draw::ans_beyond::draw_player(game, player, who.local, draw, canceled);
}
