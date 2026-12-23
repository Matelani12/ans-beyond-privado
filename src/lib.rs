//! Actions & Beyond for Horizon. The Bedrock runtime is the `ans-beyond-engine` crate
//! (`engine/`); the game side is the support module `src/glue.rs`, compiled inside the game's
//! `game` module and called from the mixins in `src/mixins/`. This crate only carries the
//! engine to them: the mod uses no `Hooks` of its own.
pub use ans_beyond_engine;

use mod_api::Hooks;

#[derive(Default)]
struct Mod;

#[mod_api::sunrise_mod]
impl Hooks for Mod {}
