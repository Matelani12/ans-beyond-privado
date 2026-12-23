// Draws a mob with its Actions & Beyond Bedrock model; a drawn mob cancels vanilla's.
fn ans_beyond_mob(
    game: &crate::game::ClientGame<'_>,
    mob: &crate::game::MobRender<'_>,
    draw: &mut crate::game::BlockEntityDraw,
    canceled: &mut bool,
) {
    crate::game::client_side::native_block_entity_draw::ans_beyond::draw_mob(game, mob, draw, canceled);
}
