//! Where a video is rendered: on the processor (CPU) or the graphics card (GPU).
//!
//! FilmCraft can draw the pictures and encode the H.264 on the GPU, and uses its CPU code for
//! whatever the GPU can't do. The CPU stays the default: its files are the same on every computer.

use filmcraft_engine::export::{self, FrameRenderer};
use filmcraft_engine::project::{ItemId, Project};
use filmcraft_engine::render::{self, RenderOptions, SourceProvider};
use filmcraft_engine::time::Tick;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::OnceCell;

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Device {
    #[default]
    Cpu,
    Gpu,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Gpu {
    pub name: Option<String>,
    /// It can draw the pictures.
    pub draws: bool,
    /// It can make the H.264 file (NVIDIA only: FilmCraft offers no way to ask other makes).
    pub encodes: bool,
    /// It is only reached through OpenGL, as in Linux inside Windows. Fetching every picture back
    /// from the card is then slower than drawing it on the CPU.
    pub through_opengl: bool,
    /// It can make an H.265 file. FilmCraft has no H.265 encoder for the CPU.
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

    fn render_rgba8(&mut self, project: &Project, seq: ItemId, t: Tick, opts: RenderOptions, sources: &dyn SourceProvider) -> Option<(usize, usize, Vec<u8>)> {
        self.0.render_rgba8(project, seq, t, opts, sources)
    }
}

/// Offer the GPU to exports that ask for it. Call once at the start.
pub fn register() {
    filmcraft_platform::register();
    // FilmCraft announces NVIDIA's constant quality only on Windows, though its Linux encoder has it too
    #[cfg(all(target_os = "linux", target_pointer_width = "64"))]
    {
        export::register_cqp_probe(export::Format::H264, filmcraft_platform::nvenc::available);
        export::register_cqp_probe(export::Format::Hevc, filmcraft_platform::nvenc::hevc_available);
    }
    export::register_frame_renderer(|| Some(Box::new(Renderer(filmcraft_gpu::ExportRenderer::new()?))));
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
    // the same graphics systems as FilmCraft's renderer, which skips OpenGL on Windows
    let backends = if cfg!(windows) { wgpu::Backends::PRIMARY } else { wgpu::Backends::PRIMARY | wgpu::Backends::GL };
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor { backends, ..wgpu::InstanceDescriptor::new_without_display_handle() });
    let adapters = pollster::block_on(instance.enumerate_adapters(backends));
    let best = adapters
        .iter()
        .map(wgpu::Adapter::get_info)
        .filter(|a| a.device_type != wgpu::DeviceType::Cpu)
        .max_by_key(|a| a.device_type == wgpu::DeviceType::DiscreteGpu);
    let through_opengl = best.as_ref().is_some_and(|a| a.backend == wgpu::Backend::Gl);
    let draws = best.is_some() && filmcraft_gpu::ExportRenderer::new().is_some();
    Gpu { name: best.map(|a| a.name), draws, encodes: nvidia_encodes(), through_opengl, encodes_h265: export::available(export::Format::Hevc) }
}

#[cfg(any(target_os = "windows", all(target_os = "linux", target_pointer_width = "64")))]
fn nvidia_encodes() -> bool {
    filmcraft_platform::nvenc::available()
}

#[cfg(not(any(target_os = "windows", all(target_os = "linux", target_pointer_width = "64"))))]
fn nvidia_encodes() -> bool {
    false
}

/// What the Export window shows.
pub async fn describe() -> Value {
    let gpu = gpu().await;
    json!({
        "default": Device::Cpu,
        "cpu": {"threads": std::thread::available_parallelism().map_or(1, usize::from)},
        "gpu": gpu,
        "gpuUsable": gpu.usable(),
    })
}

/// The device an export will really use, and why when it isn't the one that was asked for.
pub fn choose(wanted: Device, gpu: &Gpu) -> (Device, Option<&'static str>) {
    match wanted {
        Device::Gpu if !gpu.usable() => (Device::Cpu, Some("This computer has no graphics card that can render here, so the CPU is used.")),
        device => (device, None),
    }
}

/// The engine's two switches: who encodes the file, and who draws the pictures.
pub fn settings(device: Device, gpu: &Gpu) -> (&'static str, &'static str) {
    match device {
        Device::Cpu => ("off", "off"),
        Device::Gpu if gpu.through_opengl && gpu.encodes => ("auto", "off"),
        Device::Gpu => ("auto", "auto"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cpu_is_the_default_and_the_fallback() {
        let none = Gpu::default();
        let card = Gpu { name: Some("Card".into()), draws: true, ..Gpu::default() };
        assert_eq!(Device::default(), Device::Cpu);
        assert_eq!(choose(Device::Gpu, &none).0, Device::Cpu);
        assert!(choose(Device::Gpu, &none).1.is_some());
        assert_eq!(choose(Device::Gpu, &card), (Device::Gpu, None));
        assert_eq!(choose(Device::Cpu, &card), (Device::Cpu, None));
        assert_eq!(settings(Device::Cpu, &card), ("off", "off"));
        assert_eq!(settings(Device::Gpu, &card), ("auto", "auto"));
        assert_eq!(settings(Device::Gpu, &Gpu { encodes: true, through_opengl: true, ..card }), ("auto", "off"));
    }
}
