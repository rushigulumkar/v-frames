//! Where a video is rendered: on the processor (CPU) or the graphics card (GPU).
//!
//! The engine can draw the pictures and make the file on the GPU, and uses its CPU code for whatever
//! the GPU can't do. A graphics card is used whenever there is one that works, of any make; the CPU
//! is the fallback, and gives the same file on every computer.

use filmcraft_engine::export::{self, FrameRenderer};
use filmcraft_engine::project::{ItemId, Project};
use filmcraft_engine::render::{self, RenderOptions, SourceProvider};
use filmcraft_engine::time::Tick;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::OnceCell;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Device {
    Cpu,
    Gpu,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Gpu {
    pub name: Option<String>,
    /// It can draw the pictures.
    pub draws: bool,
    /// It can make the H.264 file: NVIDIA in Windows and Linux, AMD and Intel in Windows, Apple.
    pub encodes: bool,
    /// It can make an H.265 file. The engine has no H.265 encoder for the CPU.
    pub encodes_h265: bool,
}

impl Gpu {
    pub fn usable(&self) -> bool {
        self.draws || self.encodes
    }
}

struct Renderer(filmcraft_gpu::ExportRenderer);

impl FrameRenderer for Renderer {
    fn render(&mut self, project: &Project, seq: ItemId, t: Tick, opts: RenderOptions, sources: &dyn SourceProvider) -> Option<render::Image> {
        self.0.render(project, seq, t, opts, sources)
    }

    fn caps(&self) -> render::plan::DeviceCaps {
        self.0.caps()
    }

    fn shares_card(&self) -> bool {
        self.0.shares_card()
    }

    fn render_rgba8(&mut self, project: &Project, seq: ItemId, t: Tick, opts: RenderOptions, sources: &dyn SourceProvider) -> Option<(usize, usize, Vec<u8>)> {
        self.0.render_rgba8(project, seq, t, opts, sources)
    }
}

/// Offer the GPU to exports that ask for it. Call once at the start.
pub fn register() {
    filmcraft_platform::register();
    if let Some(memory) = filmcraft_platform::memory::total_physical_memory() {
        filmcraft_render::still::set_keep_bytes(kept_pictures(memory));
        vframes_memory::keep(kept_blocks(memory));
    }
    // The engine announces NVIDIA's constant quality only on Windows, though its Linux encoder has it too
    #[cfg(all(target_os = "linux", target_pointer_width = "64"))]
    {
        export::register_cqp_probe(export::Format::H264, filmcraft_platform::nvenc::available);
        export::register_cqp_probe(export::Format::Hevc, filmcraft_platform::nvenc::hevc_available);
    }
    export::room::register_free_memory(filmcraft_platform::memory::available_physical_memory);
    export::register_frame_renderer(|| Some(Box::new(Renderer(filmcraft_gpu::ExportRenderer::new()?))));
}

/// How much memory exports may use for pictures that stay the same from frame to frame.
fn kept_pictures(memory: u64) -> usize {
    (memory / 24).clamp(128 << 20, 768 << 20) as usize
}

/// How much memory that was used for one picture may be kept for the next.
fn kept_blocks(memory: u64) -> usize {
    (memory / 12).clamp(128 << 20, 2 << 30) as usize
}

/// How many threads an export may use, so that a big picture fits the memory that is free now. Each
/// thread draws a frame of its own and needs about 48 bytes for every pixel of it. 0 is all of them.
pub fn threads(width: u32, height: u32) -> u32 {
    // only Linux tells the engine what is free; Windows and Mac move memory to the disk when it's short
    let memory = filmcraft_platform::memory::total_physical_memory().unwrap_or_default();
    let kept = (kept_pictures(memory) + kept_blocks(memory)) as u64;
    filmcraft_platform::memory::available_physical_memory().map_or(0, |free| threads_for(width, height, free.saturating_sub(kept)))
}

fn threads_for(width: u32, height: u32, free: u64) -> u32 {
    let frame = u64::from(width) * u64::from(height) * 48;
    // sound, decoded video and the rest of the computer need some too
    let left = free.saturating_sub(1536 << 20);
    u32::try_from(left / frame.max(1)).unwrap_or(u32::MAX).max(2)
}

/// The graphics card in this computer and what it can do here. Asked once.
pub async fn gpu() -> &'static Gpu {
    static FOUND: OnceCell<Gpu> = OnceCell::const_new();
    FOUND
        .get_or_init(|| async {
            // opening the graphics driver blocks for a moment
            tokio::task::spawn_blocking(look_for_gpu).await.unwrap_or_default()
        })
        .await
}

fn look_for_gpu() -> Gpu {
    // the same graphics systems as the engine's renderer, which skips OpenGL on Windows
    let backends = if cfg!(windows) { wgpu::Backends::PRIMARY } else { wgpu::Backends::PRIMARY | wgpu::Backends::GL };
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor { backends, ..wgpu::InstanceDescriptor::new_without_display_handle() });
    let adapters = pollster::block_on(instance.enumerate_adapters(backends));
    let best = adapters
        .iter()
        .map(wgpu::Adapter::get_info)
        .filter(|a| a.device_type != wgpu::DeviceType::Cpu)
        .max_by_key(|a| a.device_type == wgpu::DeviceType::DiscreteGpu);
    let draws = best.is_some() && filmcraft_gpu::ExportRenderer::new().is_some();
    Gpu { name: best.map(|a| a.name), draws, encodes: encodes(), encodes_h265: export::available(export::Format::Hevc) }
}

#[cfg(target_os = "windows")]
fn encodes() -> bool {
    use filmcraft_platform::{amf, nvenc, qsv};
    nvenc::available() || amf::hevc_available() || qsv::is_available()
}

#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
fn encodes() -> bool {
    filmcraft_platform::nvenc::available()
}

#[cfg(target_os = "macos")]
fn encodes() -> bool {
    filmcraft_platform::hardware_encode::hevc_available()
}

#[cfg(not(any(target_os = "windows", target_os = "macos", all(target_os = "linux", target_pointer_width = "64"))))]
fn encodes() -> bool {
    false
}

/// What the Export window shows.
pub async fn describe() -> Value {
    let gpu = gpu().await;
    json!({
        "default": best(gpu),
        "cpu": {"threads": std::thread::available_parallelism().map_or(1, usize::from)},
        "gpu": gpu,
        "gpuUsable": gpu.usable(),
    })
}

/// The device to use when nobody chose one.
pub fn best(gpu: &Gpu) -> Device {
    if gpu.usable() { Device::Gpu } else { Device::Cpu }
}

/// The data rate, in kilobits a second, that keeps a video looking clean. For cards that can't hold
/// the quality constant (all but NVIDIA's): they need a rate.
pub fn good_rate(format: export::Format, width: u32, height: u32, fps: f64) -> u32 {
    let full_hd = f64::from(width) * f64::from(height) / f64::from(1920 * 1080);
    let kilobits = 10_000.0 * full_hd.powf(1.2) * (fps / 30.0).powf(0.6);
    // H.265 needs about 60% of the data for the same picture
    let share = if format == export::Format::Hevc { 0.6 } else { 1.0 };
    (kilobits * share).clamp(1_000.0, 200_000.0) as u32
}

/// The device an export will really use, and why when it isn't the one that was asked for.
pub fn choose(wanted: Device, gpu: &Gpu) -> (Device, Option<&'static str>) {
    match wanted {
        Device::Gpu if !gpu.usable() => (Device::Cpu, Some("This computer has no graphics card that can render here, so the CPU is used.")),
        device => (device, None),
    }
}

/// The engine's two switches: who encodes the file, and who draws the pictures.
pub fn settings(device: Device) -> (&'static str, &'static str) {
    match device {
        Device::Cpu => ("off", "off"),
        Device::Gpu => ("auto", "auto"),
    }
}

#[cfg(test)]
mod tests {
    use filmcraft_engine::Session;
    use filmcraft_engine::render::{self, RenderOptions};
    use filmcraft_engine::time::{TICKS_PER_SECOND, Tick};

    use super::*;
    use crate::{design, recipes};

    #[test]
    fn big_pictures_use_fewer_threads_when_memory_is_short() {
        assert!(threads_for(1080, 1920, 4 << 30) > 16);
        assert_eq!(threads_for(2160, 3840, 4 << 30), 6);
        assert_eq!(threads_for(2160, 3840, 1 << 30), 2);
    }

    #[test]
    fn an_export_draws_fewer_frames_at_once_when_memory_gets_short() {
        use export::room::at_once;
        let four_k = |gb: u64| at_once(8, 3840, 2160, Some(gb << 30));
        assert_eq!((four_k(8), four_k(4), four_k(3), four_k(2), four_k(0)), (8, 5, 2, 1, 1));
        assert_eq!(at_once(16, 1920, 1080, Some(4 << 30)), 16);
        // Windows and Mac don't tell
        assert_eq!(at_once(8, 3840, 2160, None), 8);
    }

    #[test]
    fn an_export_that_runs_short_goes_on_with_one_frame_at_a_time_and_misses_none() {
        use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
        let (drawing, most, done) = (AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0));
        let draw = |frame: i64| {
            let now = drawing.fetch_add(1, SeqCst) + 1;
            // the first of each task began while there was room
            if done.load(SeqCst) >= 8 {
                most.fetch_max(now, SeqCst);
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
            drawing.fetch_sub(1, SeqCst);
            done.fetch_add(1, SeqCst);
            frame
        };
        let frames = export::room::draw_all(100, 140, 4, || done.load(SeqCst) >= 4, draw);
        assert_eq!(frames, (100..140).collect::<Vec<i64>>());
        assert_eq!(most.load(SeqCst), 1);
        // short from the start, and with room all the time
        for short in [true, false] {
            assert_eq!(export::room::draw_all(0, 9, 4, || short, |frame| frame), (0..9).collect::<Vec<i64>>());
        }
    }

    #[test]
    fn a_card_is_used_when_there_is_one_and_the_cpu_is_the_fallback() {
        let none = Gpu::default();
        let card = Gpu { name: Some("Card".into()), draws: true, ..Gpu::default() };
        assert_eq!((best(&none), best(&card)), (Device::Cpu, Device::Gpu));
        assert_eq!(choose(Device::Gpu, &none).0, Device::Cpu);
        assert!(choose(Device::Gpu, &none).1.is_some());
        assert_eq!(choose(Device::Gpu, &card), (Device::Gpu, None));
        assert_eq!(choose(Device::Cpu, &card), (Device::Cpu, None));
        assert_eq!(settings(Device::Cpu), ("off", "off"));
        assert_eq!(settings(Device::Gpu), ("auto", "auto"));
    }

    #[test]
    fn cards_without_constant_quality_get_a_rate_that_suits_the_video() {
        let rate = |w, h, fps| good_rate(export::Format::H264, w, h, fps);
        assert_eq!(rate(1080, 1920, 30.0), 10_000);
        assert!((70_000..90_000).contains(&rate(2160, 3840, 60.0)));
        assert!(good_rate(export::Format::Hevc, 1080, 1920, 30.0) < rate(1080, 1920, 30.0));
        assert_eq!(rate(7680, 4320, 60.0), 200_000);
    }

    #[test]
    fn a_small_computer_keeps_fewer_pictures() {
        assert_eq!(kept_pictures(2 << 30), 128 << 20);
        assert_eq!(kept_pictures(64 << 30), 768 << 20);
        assert!((256 << 20..512 << 20).contains(&kept_pictures(8 << 30)));
    }

    /// A small video with everything v-frames made the card draw itself: still and moving text and
    /// shapes, a soft mask, a group, and a layer with noise over all of it.
    fn busy_video() -> Session {
        let mut s = Session::default();
        let mut run = |command: &str, options: Value| s.execute(command, options).unwrap_or_else(|e| panic!("{command}: {e}"));
        run("file.newSequence", json!({"name": "Busy", "width": 360, "height": 640, "fps": 30}));
        let mut place = |color: &str, track: &str| {
            let item = run("file.newColorMatte", json!({"color": color, "seconds": 2}))["item"].clone();
            run("timeline.place", json!({"item": item, "track": track, "time": 0}))["clips"][0].clone()
        };
        place("#31506b", "V1");
        let masked = place("#e0a030", "V2");
        let grouped = place("#20c080", "new");
        run("masks.add", json!({"clip": masked, "effect": "opacity", "shape": "ellipse"}));
        run("effects.setParam", json!({"clip": masked, "effect": "opacity", "mask": 0, "param": "feather", "value": 30.0}));
        run("effects.setParam", json!({"clip": grouped, "effect": "motion", "param": "scale", "value": 40.0}));
        run("effects.setParam", json!({"clip": grouped, "effect": "motion", "param": "rotation", "value": 20.0}));
        run("timeline.select", json!({"clips": [grouped]}));
        run("clip.nest", json!({"name": "Group"}));
        for (title, start) in [("Still words", 0.0), ("Later words", 0.8)] {
            let request = json!({"recipe": "lower_third", "title": title, "subtitle": "Below", "start": start, "seconds": 1.0});
            recipes::run(&mut s, None, serde_json::from_value(request).unwrap()).unwrap();
        }
        let layer = design::adjustment(&mut s, 0, 2.0).unwrap();
        s.execute("effects.apply", json!({"clips": [layer], "effect": "noise"})).unwrap();
        s.execute("effects.setParam", json!({"clip": layer, "effect": "noise", "param": "amount", "value": 8.0})).unwrap();
        // every kind of wobble for a sixth of the video each, with the edges held in every way
        for (i, kind) in [0, 1, 5, 6, 7, 8].into_iter().enumerate() {
            let part = design::adjustment(&mut s, i as i64 * TICKS_PER_SECOND / 3, 1.0 / 3.0).unwrap();
            let mut run = |command: &str, options: Value| s.execute(command, options).unwrap_or_else(|e| panic!("{command}: {e}"));
            run("effects.apply", json!({"clips": [part], "effect": "turbulent_displace"}));
            for (param, value) in [("displacement", json!(kind)), ("amount", json!(30.0)), ("size", json!(45.0)), ("complexity", json!(2.4)), ("evolution", json!(-70.0 + 50.0 * i as f64)), ("seed", json!(i)), ("pinning", json!(i % 4))] {
                run("effects.setParam", json!({"clip": part, "effect": "turbulent_displace", "param": param, "value": value}));
            }
        }
        s
    }

    /// Needs a graphics card, and passes without looking where there is none.
    #[tokio::test]
    async fn the_card_draws_the_same_pictures_as_the_cpu() {
        if !gpu().await.draws {
            eprintln!("no graphics card here: pictures not compared");
            return;
        }
        let s = busy_video();
        let id = s.state.active_sequence.unwrap();
        let provider = s.media.provider(s.project.clone(), s.services.clone());
        let next = std::sync::atomic::AtomicI64::new(0);
        // several renderers at once, as in an export
        std::thread::scope(|threads| {
            for _ in 0..4 {
                threads.spawn(|| {
                    let mut card = filmcraft_gpu::ExportRenderer::new().unwrap();
                    loop {
                        let frame = next.fetch_add(3, std::sync::atomic::Ordering::Relaxed);
                        if frame >= 60 {
                            break;
                        }
                        let t = Tick(frame * TICKS_PER_SECOND / 30);
                        let options = RenderOptions::default();
                        let cpu = render::render_sequence(&s.project, id, t, options, &provider).over_black_rgba8();
                        let drawn = card.render_rgba8(&s.project, id, t, options, &provider).expect("the card draws this itself").2;
                        assert_eq!(drawn.len(), cpu.len());
                        let mut far: Vec<u8> = drawn.iter().zip(&cpu).map(|(a, b)| a.abs_diff(*b)).collect();
                        let mean = far.iter().map(|d| f64::from(*d)).sum::<f64>() / far.len() as f64;
                        far.sort_unstable();
                        let most = far[far.len() * 99 / 100];
                        assert!(mean < 1.5 && most <= 6, "frame {frame}: {mean:.2} apart on average, 99% within {most}");
                        assert!(cpu.chunks(4).any(|p| p != &cpu[..4]), "frame {frame} is empty");
                    }
                });
            }
        });
    }
}
