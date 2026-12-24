//! A faster way to read a finished picture back through OpenGL.
//!
//! Added for v-frames. On Linux inside Windows (Mesa's OpenGL over Direct3D 12) copying a 4K
//! texture into a buffer takes about 40 ms, which alone caps an export at 25 frames a second. A
//! compute pass that packs the texture into a buffer on the card, and then a buffer to buffer
//! copy, takes about 3 ms. Other graphics systems copy textures at full speed and don't use this.

const WGSL: &str = "
@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var<storage, read_write> bytes: array<u32>;

@compute @workgroup_size(16, 16)
fn main(@builtin(global_invocation_id) p: vec3<u32>) {
    let size = textureDimensions(picture);
    if p.x < size.x && p.y < size.y {
        bytes[p.y * size.x + p.x] = pack4x8unorm(textureLoad(picture, vec2<i32>(p.xy), 0));
    }
}
";

pub(crate) struct PackStage {
    pipeline: wgpu::ComputePipeline,
    /// The packed picture on the card, and its size in bytes.
    packed: Option<(wgpu::Buffer, u64)>,
}

impl PackStage {
    /// None where the ordinary copy is fast, or the device can't run the pass.
    pub(crate) fn new(device: &wgpu::Device) -> Option<Self> {
        let l = device.limits();
        let able = l.max_storage_buffers_per_shader_stage >= 1 && l.max_compute_invocations_per_workgroup >= 256;
        if device.adapter_info().backend != wgpu::Backend::Gl || !able {
            return None;
        }
        crate::capture_fx_errors(device, || {
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("export-pack"), source: wgpu::ShaderSource::Wgsl(WGSL.into()) });
            let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("export-pack"),
                layout: None,
                module: &module,
                entry_point: Some("main"),
                compilation_options: Default::default(),
                cache: None,
            });
            Self { pipeline, packed: None }
        })
    }

    /// Record the read-back of the RGBA8 picture `view` of `w`×`h` pixels into `into`, its rows
    /// without padding. False, with nothing recorded, when it is too large for the device.
    pub(crate) fn record(
        &mut self,
        device: &wgpu::Device,
        enc: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        (w, h): (u32, u32),
        into: &wgpu::Buffer,
    ) -> bool {
        let size = u64::from(w) * u64::from(h) * 4;
        let l = device.limits();
        if size > l.max_buffer_size || size > l.max_storage_buffer_binding_size || w.max(h).div_ceil(16) > l.max_compute_workgroups_per_dimension {
            return false;
        }
        if self.packed.as_ref().is_none_or(|(_, have)| *have != size) {
            let usage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC;
            self.packed = Some((device.create_buffer(&wgpu::BufferDescriptor { label: Some("export-pack"), size, usage, mapped_at_creation: false }), size));
        }
        let Some((packed, _)) = &self.packed else { return false };
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("export-pack"),
            layout: &self.pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(view) },
                wgpu::BindGroupEntry { binding: 1, resource: packed.as_entire_binding() },
            ],
        });
        {
            let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("export-pack"), timestamp_writes: None });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &bind, &[]);
            pass.dispatch_workgroups(w.div_ceil(16), h.div_ceil(16), 1);
        }
        enc.copy_buffer_to_buffer(packed, 0, into, 0, size);
        true
    }
}
