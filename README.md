# Actions & Beyond for Starling

Actions & Stuff's animated mobs, players and first person arms on
[Starling](https://github.com/starling-client/starling). This native mod reimplements the Actions & Beyond 1.13 Fabric
port's Bedrock entity runtime in Rust: Molang, geometry, animations, animation and render
controllers, attachables. The models, animations, textures and sounds come from your own copy of
the mod, built into this mod's `assets/` on your computer.

Version 1.2.1, for Minecraft 26.3, pinned to Starling v0.9.3
(`e8f7d1528fd3384287110e52b62f770e0bae0df6`) and horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.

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
- A solid colour outline on a dark item comes out darker than the colour picked: the game's item
  shader multiplies it by the item's texture. The glint style doesn't have this limit.

## Build

`cargo sunrise-mod build` in this folder writes the package under `target/sunrise-mod/`.

Starling's compile service takes at most 32 MiB per request, so the packed mod has to stay under
that. The PNGs are optimised without loss, and the pack's own enchantment glint textures
(`textures/entity/attachable/glint/`) are left out: they are only used by the `ansglint` material,
which is additive, and this port never draws additive layers (the game's glint is used instead).

Settings are on the K screen and in `config/ans_beyond.txt` (written on first start; the game reads
changes within a second).

## Layout

| Path | What |
| --- | --- |
| `sunrise-mod.toml` | Identity, the `[native]` pins, the support module and the mixins |
| `src/lib.rs` | The mod's crate: carries the engine and the hooks, which call the support module through a table it installs on the first frame |
| `src/engine/` | The Bedrock runtime, plain Rust with no dependencies |
| `assets/ans/models.pack`, `assets/ans/models/` | The models', animations' and bundles' JSON, compressed: Starling's compile server takes at most 64 MB unpacked. The first is the table, the second the pieces it points into, read when they're needed. `tools/models_pack.py unpack` and `pack` turn them into loose files and back |
| `assets/ans/texture_sheets.json` | Where the texels of each of the pack's textures went (see Memory) |
| `src/glue.rs` | The game side, compiled as `crate::game::client_side::native_block_entity_draw::ans_beyond` (`[[native.module]]`) |
| `src/mixins/` | One helper per `[[native.mixin]]` row |

Starling v0.9.3 lets a mod replace only some of its functions, so mobs, players, the hands, lights,
the K key and the settings screen arrive through the game's hooks. The mixins cover the rest: the
frame (`native_render_frame_pre`), vanilla's first person arm (`first_person_arm`) and the outline
of a held item the game draws itself (`submit_item_world`).

## Memory

The game stitches every texture under `textures/entity/` into one atlas when it starts, drawn or
not, so each costs its width x height x 4 bytes, however small its PNG. `tools/texture_sheets.py`
cuts them to the rectangles the models use and keeps equal ones once: 181 MB of texels became 41.
It has run on the textures here; for newly converted ones, run it again after `models_pack.py pack`.
`tools/texels.py` compares two builds face by face (`src/engine/examples/texels.rs` writes them).

A start into a world, on Linux with a software renderer, before and after: 1283 and 1052 MiB when
the pipelines are ready, 1850 and 1550 MiB ten seconds into the world.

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

The whole mod builds with `cargo sunrise-mod build` against the pinned Starling.

## Licence and credits

The code in this repository is MIT (`LICENSE`). It contains none of Actions & Stuff's assets:
those are Oreville Studios' and not licensed for redistribution, so `assets/` is built from your
own jar and is never committed or shared. The item effects are inspired by Jacaranda, which
belongs to Tixul and Godku; nothing of Jacaranda is in this repository. See `CREDITS.md`, and
`CHANGELOG.md` for every change.
