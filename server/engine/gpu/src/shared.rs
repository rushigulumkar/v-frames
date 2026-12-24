//! How the export's renderers take turns on the graphics card.
//!
//! Added for v-frames. An export runs several renderers at once. On Vulkan, Metal and Direct3D
//! each has its own compositor and they record side by side. OpenGL has one connection for the
//! whole process, so there they only waited for each other; every renderer also sent every picture
//! to the card again, and wgpu ends the program when one waits longer than six seconds. Through
//! OpenGL all renderers therefore share one compositor, and everything that touches the card runs
//! on one thread of its own. Planning a frame, converting its pictures and copying the finished
//! frame out still happen side by side.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, OnceLock, Weak};

use filmcraft_render::plan::{DeviceCaps, FramePlan};

use crate::{GpuCompositor, MappedOutput, PreparedPlan, UploadKey, prepare_new};

/// The compositor all OpenGL renderers share, and the frames it can take buffers back from.
pub(crate) struct Shared {
    /// Only ever locked on the card's own thread, where nothing can wait for it.
    compositor: Mutex<Option<GpuCompositor>>,
    copied: Mutex<Vec<MappedOutput>>,
    uploaded: Arc<Mutex<HashSet<UploadKey>>>,
    raw16: bool,
    caps: DeviceCaps,
}

/// The thread all OpenGL work runs on. A pool of one: work it splits up stays on it, so it can
/// never end up waiting for another frame.
fn thread() -> Option<&'static rayon::ThreadPool> {
    static THREAD: OnceLock<Option<rayon::ThreadPool>> = OnceLock::new();
    THREAD.get_or_init(|| rayon::ThreadPoolBuilder::new().num_threads(1).thread_name(|_| "graphics-card".into()).build().ok()).as_ref()
}

impl Shared {
    /// The compositor in use, or a new one when no renderer is left from the last export.
    fn get(device: &wgpu::Device, queue: &wgpu::Queue, thread: &rayon::ThreadPool) -> Arc<Self> {
        static CURRENT: Mutex<Weak<Shared>> = Mutex::new(Weak::new());
        let mut current = CURRENT.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(shared) = current.upgrade() {
            return shared;
        }
        let compositor = thread.install(|| GpuCompositor::new(device, queue));
        let shared = Arc::new(Self {
            copied: Mutex::default(),
            uploaded: compositor.uploaded.clone(),
            raw16: compositor.uploads_raw_16bit(),
            caps: compositor.caps(),
            compositor: Mutex::new(Some(compositor)),
        });
        *current = Arc::downgrade(&shared);
        shared
    }

    fn with<R: Send>(&self, thread: &rayon::ThreadPool, f: impl FnOnce(&mut GpuCompositor) -> Option<R> + Send) -> Option<R> {
        thread.install(|| {
            let mut compositor = self.compositor.lock().unwrap_or_else(|e| e.into_inner());
            let compositor = compositor.as_mut()?;
            for done in std::mem::take(&mut *self.copied.lock().unwrap_or_else(|e| e.into_inner())) {
                compositor.reuse(done);
            }
            f(compositor)
        })
    }

    /// Convert what the card doesn't hold yet, before asking for a turn.
    fn prepare(&self, plan: &FramePlan) -> PreparedPlan {
        let uploaded = self.uploaded.lock().unwrap_or_else(|e| e.into_inner()).clone();
        prepare_new(plan, self.raw16, &uploaded)
    }
}

impl Drop for Shared {
    /// Its textures are freed through OpenGL too.
    fn drop(&mut self) {
        let compositor = self.compositor.get_mut().unwrap_or_else(|e| e.into_inner()).take();
        let copied = std::mem::take(self.copied.get_mut().unwrap_or_else(|e| e.into_inner()));
        if let Some(thread) = thread() {
            thread.install(move || drop((compositor, copied)));
        }
    }
}

/// One renderer's way to the card.
pub(crate) enum Card {
    Own(Box<GpuCompositor>),
    Shared(Arc<Shared>, &'static rayon::ThreadPool),
}

impl Card {
    pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        match thread() {
            Some(thread) if device.adapter_info().backend == wgpu::Backend::Gl => Self::Shared(Shared::get(device, queue, thread), thread),
            _ => Self::Own(Box::new(GpuCompositor::new(device, queue))),
        }
    }

    pub(crate) fn caps(&self) -> DeviceCaps {
        match self {
            Self::Own(compositor) => compositor.caps(),
            Self::Shared(shared, _) => shared.caps,
        }
    }

    /// The frame as opaque 8-bit sRGB RGBA. With a compositor of its own, a picture is converted
    /// when it is uploaded, so one the card already holds costs nothing.
    pub(crate) fn rgba8(&mut self, plan: &FramePlan) -> Option<(u32, u32, Vec<u8>)> {
        match self {
            Self::Own(compositor) => compositor.render_export_rgba8_prepared(plan, None),
            Self::Shared(shared, thread) => {
                let prep = shared.prepare(plan);
                let drawn = shared.with(thread, |c| c.render_export_rgba8_mapped(plan, &prep))?;
                let pixels = drawn.pixels();
                let (w, h) = (drawn.w, drawn.h);
                shared.copied.lock().unwrap_or_else(|e| e.into_inner()).push(drawn);
                Some((w, h, pixels?))
            }
        }
    }

    /// The frame as premultiplied linear light.
    pub(crate) fn floats(&mut self, plan: &FramePlan) -> Option<(u32, u32, Vec<f32>)> {
        match self {
            Self::Own(compositor) => compositor.render_export_prepared(plan, None),
            Self::Shared(shared, thread) => {
                let prep = shared.prepare(plan);
                shared.with(thread, |c| c.render_export_prepared(plan, Some(&prep)))
            }
        }
    }

    /// The frame as a texture of its own.
    pub(crate) fn texture(&mut self, plan: &FramePlan) -> Option<wgpu::Texture> {
        match self {
            Self::Own(compositor) => compositor.render_export_rgba8_texture(plan, None),
            Self::Shared(shared, thread) => {
                let prep = shared.prepare(plan);
                shared.with(thread, |c| c.render_export_rgba8_texture(plan, Some(&prep)))
            }
        }
    }
}
