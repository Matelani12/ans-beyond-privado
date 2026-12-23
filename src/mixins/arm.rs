// Vanilla's first person arm is left out while Actions & Beyond's own arms are drawn.
fn ans_beyond_arm() -> ::core::ops::ControlFlow<()> {
    if crate::game::client_side::native_block_entity_draw::ans_beyond::arms_drawn() {
        return ::core::ops::ControlFlow::Break(());
    }
    ::core::ops::ControlFlow::Continue(())
}
