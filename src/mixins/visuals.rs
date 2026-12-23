// Each frame's coloured lights: an enchanted held item lights its surroundings.
fn ans_beyond_visuals(game: &crate::game::Game<'_>, lights: &mut Vec<::mod_api::ColoredLight>) {
    crate::game::ans_beyond::visuals(game, lights);
}
