# FilmCraft's drawing and export code, changed for faster exports

These three folders come from [FilmCraft](https://github.com/storytold/filmcraft) by the ArtCraft team and its contributors, MIT or Apache-2.0, commit `323d3456cd12bc3e4134421c413b636dd5064d9b`:

- `render/` is `crates/render`: it decides how each frame is drawn, and draws it on the CPU.
- `gpu/` is `crates/gpu`: it draws frames on the graphics card.
- `export/` is `crates/export`: it takes the frames through drawing, encoding and the finished file.

Everything else in v-frames still uses FilmCraft unchanged. `../Cargo.toml` swaps in these three with a `[patch]`. FilmCraft's licences and notice are kept here, and the changes are offered under the same licences.

## What v-frames changed, and why

Exports of videos made of text and shapes hardly used the graphics card: it waited for the CPU, which drew every frame again.

| Change | Where | Why |
| --- | --- | --- |
| Text and shapes that stand still are drawn once and kept. How much is kept follows the computer's memory, up to 768 MB | `render/src/still.rs` (new), `graphic_clip.rs`, `plan.rs` | They were drawn again for every frame |
| Graphics with effects or opacity masks, and nested sequences, are placed by the card | `render/src/plan.rs`, `still.rs` | One of them sent the whole frame to the CPU |
| The noise effect runs on the card | `gpu/src/fx.rs`, `fx.wgsl`, `render/src/gpufx.rs`, `vfx/color.rs` | One noise layer sent the whole frame to the CPU |
| Effects use 16-bit pictures where 32-bit ones can't be drawn to | `gpu/src/fx.rs` | Through OpenGL the card's effects were switched off |
| Finished frames are packed on the card before they are read back | `gpu/src/pack.rs` (new) | Through OpenGL, reading a 4K frame took 40 ms instead of 3 ms |
| Through OpenGL, all renderers share one thread and one store of pictures | `gpu/src/shared.rs` (new), `export_renderer.rs`, `lib.rs` | They only waited for each other, sent every picture to the card up to four times, and one that waited 6 seconds stopped the whole program |
| Pictures kept on the card are limited by size too, and no longer keep a second copy in the computer's memory | `gpu/src/lib.rs` | Full 4K layers could fill both |
| Each drawing thread takes the next frame as soon as it is done | `export/src/job.rs` | All threads waited for the slowest frame of every group |

OpenGL is what Linux inside Windows (WSL) offers. On Vulkan, Metal and Direct3D all of these apply except the 16-bit pictures, the packing and the sharing.

FilmCraft's own tests are not run for these copies, because they need its test files. `server/src/hardware.rs` checks that the card's pictures match the CPU's.

## Taking a newer FilmCraft

Copy the three folders again from the new commit, repeat the changes above, and update the commit here, in `../Cargo.toml` and in all three `Cargo.toml` files. A change that FilmCraft has made itself by then can be dropped.
