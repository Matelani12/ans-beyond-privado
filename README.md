# Actions & Beyond for Horizon

Actions & Stuff's animated mobs, players and first person arms on
[Horizon](https://playhorizon.dev). This native mod reimplements the Actions & Beyond 1.13 Fabric
port's Bedrock entity runtime in Rust: Molang, geometry, animations, animation and render
controllers, attachables. The models, animations, textures and sounds come from your own copy of
the mod, built into this mod's `assets/` on your computer.

Version 1.2.0, for Minecraft 26.3, pinned to Horizon `0b14f8acfd97fa2c750e42795249dcc981178ca4`
(Nightly 2026-11-18) and horizon-mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.

## What it does

- Every mob Actions & Stuff animates is drawn with its model, animations, sounds and variants,
  including composed textures (sheep wool in its dye colour).
- Players are drawn with A&B's model and your skin, including expressions, worn armour on A&B's
  bones and on morphs, held items in A&B's hands, and the pack's 3D held items.
- First person: A&B's arms and their animations replace vanilla's, with the pack's 3D items
  held in the animated hand.
- The pack's settings (morphs, armour visibility, holstered weapons and the rest) on Actions &
  Stuff's own settings screen (press K), plus this port's Viewmodel settings (arm size, height,
  side and depth, item size).
- Item effects for enchanted items, under Item outline (K): an outline (glint or solid colour,
  size, on held items and worn armour), a breathing glow, enchanting table glyphs flying into the
  item in your hand, sparkles in the outline colour, and coloured light round you. They're this
  port's own, inspired by Jacaranda by Tixul and Godku (which belongs to them; none of its code
  or assets are here), with the outline's geometry from Enchantment Glint Outline (CC0).

What it doesn't do (yet):
- Particles from the pack's animations aren't drawn.
- Additive and translucent layers (some glowing eyes) are left out; emissive layers draw full bright.
- A few queries answer 0 (biome, some camera queries).
- A solid colour outline on a dark item comes out darker than the colour picked: Horizon's item
  shader multiplies it by the item's texture. The glint style doesn't have this limit.

## Install

You need Horizon's launcher, and your own copy of the Actions & Beyond 1.13 Fabric jar
(`ActionsAndStuff-1_13-port3.jar` or later).

1. Build the assets from your jar (Python 3 and Pillow), into this folder:

   ```
   python3 tools/build_content.py <the jar unpacked> .
   ```

2. Pack the mod: `cargo horizon-mod build` writes `target/horizon-mod/ans_beyond.hmod`.
3. Put it in the instance's `horizon-native-mods/` folder, turn it on (Mods page), and build
   (Mods page, Build, then "I trust these mods: build"; or
   `horizon-launcher native-build --trust-native-code`).
4. Play. The settings are on the K screen and in `config/ans_beyond.txt` (written on first start;
   the game reads changes within a second).

Upgrading from 1.1 or earlier: remove `ans_beyond-*.hnmod` from `horizon-native-mods/` and
`ans.hmod` from `horizon-mods/`. This one file replaces both.

## Layout

| Path | What |
| --- | --- |
| `horizon-mod.toml` | Identity, the `[native]` pins, the support module and the mixins |
| `src/lib.rs` | The mod's crate: carries the engine; uses no hooks of its own |
| `src/engine/` | The Bedrock runtime, plain Rust with no dependencies |
| `src/glue.rs` | The game side, compiled as `crate::game::ans_beyond` (`[[native.module]]`) |
| `src/mixins/` | One helper per `[[native.mixin]]` row |
| `tools/` | `build_content.py` (assets from your jar) and preview tools |

The mixins patch the functions that fire Horizon's own hooks: `render_living_pre` (mobs),
`render_player_pre` (players), `render_frame_pre`, `visuals`, `client_resources_reloaded`,
`input_key` (the K key), the screen render, click and scroll hooks, and `hand_geometry` (first
person). `mob_render_listened` is overwritten to say the render hooks are always wanted.

## Performance

The engine animates and meshes on the render thread. Measured with `src/engine/examples/bench.rs`
on one core, counted with callgrind (instructions per draw, steady state):

| Draw | Instructions |
| --- | --- |
| A zombie | 450k |
| A villager | 810k |
| A player, third person, holding a sword | 1.36M |
| The first person arms | 1.37M per frame |

On a typical desktop CPU that is roughly 0.05 to 0.15 ms per mob and 0.2 to 0.3 ms per player.
A mob type's data loads once, the first time one is drawn (1 to 20 ms; the player's 140 ms).

## Build and test

The engine is plain Rust (`src/engine`). With your assets built into `assets/`:

```
cd src/engine
cargo test --release                                          # unit tests
ANS_DATA=../../assets/ans cargo test --release                # also every Molang expression in the data
cargo run --release --example sweep -- ../..                  # every held item, both hands, both views
cargo run --release --example allmobs -- ../.. 1 idle         # every mob type
cargo run --release --example bench -- ../..                  # what a draw costs
```

The whole mod builds with the launcher against the pinned Nightly:
`horizon-launcher native-build . --trust-native-code`.

## Licence and credits

The code in this repository is MIT (`LICENSE`). It contains none of Actions & Stuff's assets:
those are Oreville Studios' and not licensed for redistribution, so `assets/` is built from your
own jar and is never committed or shared. The item effects are inspired by Jacaranda, which
belongs to Tixul and Godku; nothing of Jacaranda is in this repository. See `CREDITS.md`, and
`CHANGELOG.md` for every change.
