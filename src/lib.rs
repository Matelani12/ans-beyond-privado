//! Actions & Beyond for Starling. The Bedrock runtime is the `ans-beyond-engine` crate
//! (`engine/`); the game side is the support module `src/glue.rs`, compiled inside the game.
//!
//! The game lets a mod replace only some of its functions, so most of the work arrives through
//! `Hooks`. This crate can't call the support module, so the module hands it its functions
//! ([`bridge`]) on the first frame, and the hooks here pass on to them.
pub use ans_beyond_engine;

use mod_api::*;

/// The support module's functions, as the hooks call them.
pub mod bridge {
    use mod_api::*;
    use std::sync::OnceLock;

    pub struct Bridge {
        pub living: fn(&dyn ClientHost, &mut RenderLivingPreEvent<'_>),
        pub player: fn(&dyn ClientHost, &mut RenderPlayerPreEvent<'_>),
        pub hand: fn(&dyn ClientHost, &mut RenderHandEvent<'_, '_>),
        pub visuals: fn(&dyn ClientHost, &mut VisualsEvent<'_>),
        pub reload: fn(),
        pub key: fn(&mut dyn ClientHost, &mut InputKeyEvent<'_>),
        pub menu_draw: fn(&dyn ClientHost, &mut ScreenRenderPostEvent<'_>),
        pub menu_click: fn(&mut dyn ClientHost, &mut ScreenMouseButtonPressedPreEvent<'_>),
        pub menu_scroll: fn(&mut dyn ClientHost, &mut ScreenMouseScrolledPreEvent<'_>),
    }

    static BRIDGE: OnceLock<Bridge> = OnceLock::new();

    /// Called by the support module every frame; only the first call counts.
    pub fn install(make: fn() -> Bridge) {
        BRIDGE.get_or_init(make);
    }

    pub(crate) fn get() -> Option<&'static Bridge> {
        BRIDGE.get()
    }
}

#[derive(Default)]
struct Mod;

#[mod_api::sunrise_mod]
impl Hooks for Mod {
    // Mobs: Actions & Beyond's Bedrock model in place of vanilla's.
    fn render_living_pre(&self, host: &dyn ClientHost, event: &mut RenderLivingPreEvent<'_>) -> Flow {
        if let Some(b) = bridge::get() {
            (b.living)(host, event);
        }
        Flow::Continue
    }
    // Players: A&B's player model with the player's own skin.
    fn render_player_pre(&self, host: &dyn ClientHost, event: &mut RenderPlayerPreEvent<'_>) -> Flow {
        if let Some(b) = bridge::get() {
            (b.player)(host, event);
        }
        Flow::Continue
    }
    // First person: A&B's arms and held items.
    fn render_hand(&self, host: &dyn ClientHost, event: &mut RenderHandEvent<'_, '_>) -> Flow {
        if let Some(b) = bridge::get() {
            (b.hand)(host, event);
        }
        Flow::Continue
    }
    // Coloured light from enchanted held items.
    fn visuals(&self, host: &dyn ClientHost, event: &mut VisualsEvent<'_>) {
        if let Some(b) = bridge::get() {
            (b.visuals)(host, event);
        }
    }
    // Resource packs changed: the Bedrock data is read again.
    fn client_resources_reloaded(&self, _: &dyn ClientReloadHost, _: &mut ClientResourcesReloadedEvent) {
        if let Some(b) = bridge::get() {
            (b.reload)();
        }
    }
    // The menu key (K) opens the Actions & Stuff screen.
    fn input_key(&self, host: &mut dyn ClientHost, event: &mut InputKeyEvent<'_>) {
        if let Some(b) = bridge::get() {
            (b.key)(host, event);
        }
    }
    // The Actions & Stuff screen: drawn, clicked and scrolled.
    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if let Some(b) = bridge::get() {
            (b.menu_draw)(host, event);
        }
    }
    fn screen_mouse_button_pressed_pre(&self, host: &mut dyn ClientHost, event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
        if let Some(b) = bridge::get() {
            (b.menu_click)(host, event);
        }
        Flow::Continue
    }
    fn screen_mouse_scrolled_pre(&self, host: &mut dyn ClientHost, event: &mut ScreenMouseScrolledPreEvent<'_>) -> Flow {
        if let Some(b) = bridge::get() {
            (b.menu_scroll)(host, event);
        }
        Flow::Continue
    }
}
