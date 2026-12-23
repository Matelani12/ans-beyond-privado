// Each frame's coloured lights: an enchanted held item lights its surroundings.
fn ans_beyond_visuals(game: &crate::game::ClientGame<'_>, lights: &mut Vec<::mod_api::ColoredLight>) {
    crate::game::client_side::native_block_entity_draw::ans_beyond::visuals(game, lights);
}
