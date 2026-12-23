// Draws a player with Actions & Beyond's player model and its own skin.
fn ans_beyond_player(
    game: &crate::game::Game<'_>,
    player: &crate::game::MobRender<'_>,
    who: &crate::game::PlayerRender<'_>,
    draw: &mut crate::game::BlockEntityDraw,
    canceled: &mut bool,
) {
    crate::game::ans_beyond::draw_player(game, player, who.local, draw, canceled);
}
