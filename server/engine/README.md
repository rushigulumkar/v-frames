# The engine's drawing and export code, changed for faster exports

These four folders come from the editing engine that is credited at the end of the [main README](../../README.md#credits). [NOTICE](NOTICE) and the licence files in each folder must stay with them.

- `render/` is `crates/render`: it decides how each frame is drawn, and draws it on the CPU.
- `gpu/` is `crates/gpu`: it draws frames on the graphics card.
- `project/` is `crates/project`: it holds the project and the list of effects.
- `export/` is `crates/export`: it takes the frames through drawing, encoding and the finished file.

Everything else in v-frames still uses the engine unchanged. `../Cargo.toml` swaps in these four with a `[patch]`. The changes are offered under the engine's own licences, MIT or Apache-2.0.

## What v-frames changed, and why

Exports of videos made of text and shapes hardly used the graphics card: it waited for the CPU, which drew every frame again.

| Change | Where | Why |
| --- | --- | --- |
| Text and shapes that stand still are drawn once and kept. How much is kept follows the computer's memory, up to 768 MB | `render/src/still.rs` (new), `graphic_clip.rs`, `plan.rs` | They were drawn again for every frame |
| Graphics with effects or opacity masks, and nested sequences, are placed by the card | `render/src/plan.rs`, `still.rs` | One of them sent the whole frame to the CPU |
| The noise and turbulent displace effects run on the card | `gpu/src/fx.rs`, `fx.wgsl`, `render/src/gpufx.rs`, `vfx/color.rs` | One layer with either sent the whole frame to the CPU |
| Effects use 16-bit pictures where 32-bit ones can't be drawn to | `gpu/src/fx.rs` | Through OpenGL the card's effects were switched off |
| Finished frames are packed on the card before they are read back | `gpu/src/pack.rs` (new) | Through OpenGL, reading a 4K frame took 40 ms instead of 3 ms |
| Through OpenGL, all renderers share one thread and one store of pictures | `gpu/src/shared.rs` (new), `export_renderer.rs`, `lib.rs` | They only waited for each other, sent every picture to the card up to four times, and one that waited 6 seconds stopped the whole program |
| Pictures kept on the card are limited by size too, and no longer keep a second copy in the computer's memory | `gpu/src/lib.rs` | Full 4K layers could fill both |
| Each drawing thread takes the next frame as soon as it is done | `export/src/job.rs` | All threads waited for the slowest frame of every group |
| A frame goes to the card in one piece, in textures and buffers that are used again | `gpu/src/lib.rs`, `buffers.rs` (new), `composite.wgsl` | Five deliveries for each frame, with new textures and buffers every time, took longer than drawing did. In WSL, making buffers could also stop the graphics driver for good |
| Before every batch and every frame, an export looks at how much memory is free, and draws fewer frames at once when it is short | `export/src/room.rs` (new), `job.rs` | It looked only once, at the start. When another program needed memory later, Linux stopped v-frames |
| As many frames are prepared at once as there are threads, when they share the card | `export/src/pipeline.rs`, `registry.rs` | Four at a time kept the card waiting |
| On the CPU, graphics that don't change are kept too, and only the area they cover is drawn | `render/src/lib.rs`, `blend.rs` | Every one of them was a full frame of work, however small |
| On the CPU, turbulent displace works its noise out on a grid, and noise looks its colour curves up | `render/src/vfx/distort.rs`, `vfx.rs`, `gpufx.rs` | The same sums were done for every pixel. The largest difference measured is 1/40 pixel |

## What v-frames added

| Addition | Where |
| --- | --- |
| 14 effects: motion blur that follows a clip's own movement, person cutout, portrait blur, depth focus, haze and parallax, light wrap, halation, film density and grain, and repairs for fringes, rolling shutter, noise and flicker bands | `project/src/effect/vframes.rs`, `render/src/vfx/people.rs`, `film.rs`, `repair.rs` |
| For the design themes: 29 moving backgrounds, halftone, dither, photocopy, ribbed glass and old video tape, and 7 transitions | `project/src/effect/vframes.rs`, `vtransition.rs`, `render/src/vfx/backdrops.rs`, `prints.rs`, `render/src/transitions/themes.rs` |
| Pencil drawings that grow stroke by stroke, from pictures that say when each stroke came | `project/src/effect/vframes.rs`, `render/src/vfx/prints.rs` |
| Shapes whose outline draws itself, and shapes that turn into another | `project/src/graphic.rs`, `render/src/outline.rs`, `graphic_clip.rs` |
| Controllers: an invisible clip whose movement others follow | `project/src/effect/vframes.rs`, `track.rs`, `render/src/lib.rs`, `plan.rs`, `still.rs` |
| Tracking that gives every point it followed, and smooth edges for a picture pinned by its corners | `render/src/track.rs`, `vfx/distort.rs` |
| Maps: what a model saw in a clip, one small picture for each frame, kept in files. The effects only read them. `server/src/seeing.rs` makes them | `render/src/maps.rs` |

`../memory` belongs to this too: it keeps big blocks of memory for the next picture. A 4K export spent more than half of its processor time on getting new ones. On Linux it also makes the system's allocator give back what v-frames no longer uses (`../memory/src/system.rs`): after some looks, one short export and one transcription, about 2 GB lay unused.

OpenGL is what Linux inside Windows (WSL) offers. On Vulkan, Metal and Direct3D all of these apply except the 16-bit pictures, the packing and the sharing.

The engine's own tests for `render/` run with `cargo test -p vframes-server -p filmcraft-render --features engine-tests --lib`, in the `server` folder. `render/src/vfx/vframes_tests.rs` checks the added effects. The tests of `gpu/`, `export/` and `project/` are not run. `server/src/hardware.rs` checks that the card's pictures match the CPU's.

## Taking a newer engine

Copy the four folders again from the new commit, repeat the changes above, and update the commit in the main README, in `../Cargo.toml` and in all four `Cargo.toml` files. A change that the engine has made itself by then can be dropped.
