//! Buffers that are used again for every frame.
//!
//! Added for v-frames. Each draw made a buffer for its numbers and each picture one to travel to
//! the card in, and all were freed when the frame was done. In Mesa's Direct3D driver (Linux
//! inside Windows) that is slow, and now and then the driver stops for good: making a buffer, it
//! frees one that has been lying around for a second, and waits for a lock it already holds. An
//! export that has its buffers makes no new ones.

use std::sync::{Arc, Mutex, PoisonError};

/// The numbers of all draws of a frame, in one buffer.
pub(crate) struct Numbers {
    buffers: Vec<wgpu::Buffer>,
    /// The buffer being filled, what is in it, and how much of that is on its way to the card.
    current: usize,
    bytes: Vec<u8>,
    sent: usize,
    align: usize,
    /// Commands that bring numbers to the card; they go before everything else.
    on_the_way: Vec<wgpu::CommandBuffer>,
}

/// One draw's part of [`Numbers`].
pub(crate) struct Slot {
    buffer: wgpu::Buffer,
    offset: u64,
    size: u64,
}

impl Slot {
    pub(crate) fn binding(&self) -> wgpu::BindingResource<'_> {
        wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: &self.buffer, offset: self.offset, size: std::num::NonZeroU64::new(self.size) })
    }
}

impl Numbers {
    const SIZE: usize = 64 << 10;

    pub(crate) fn new(device: &wgpu::Device) -> Self {
        let align = device.limits().min_uniform_buffer_offset_alignment.max(16) as usize;
        Self { buffers: Vec::new(), current: 0, bytes: Vec::new(), sent: 0, align, on_the_way: Vec::new() }
    }

    /// Room for `numbers`, which are on the card once the commands of [`finish`](Self::finish) were submitted.
    pub(crate) fn slot(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, travel: Option<&mut Travel>, numbers: impl Iterator<Item = [u8; 4]>) -> Slot {
        self.bytes.resize(self.bytes.len().next_multiple_of(self.align), 0);
        // (a draw has a few hundred bytes of them)
        if self.bytes.len() + 4096 > Self::SIZE {
            self.send(device, queue, travel);
            self.current += 1;
            self.bytes.clear();
            self.sent = 0;
        }
        while self.buffers.len() <= self.current {
            self.buffers.push(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("numbers"),
                size: Self::SIZE as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        let offset = self.bytes.len();
        self.bytes.extend(numbers.flatten());
        self.bytes.resize(self.bytes.len().next_multiple_of(16), 0);
        Slot { buffer: self.buffers[self.current].clone(), offset: offset as u64, size: (self.bytes.len() - offset) as u64 }
    }

    /// Send what is new.
    fn send(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, travel: Option<&mut Travel>) {
        if let (Some(new), Some(buffer)) = (self.bytes.get(self.sent..).filter(|new| !new.is_empty()), self.buffers.get(self.current)) {
            match travel.and_then(|travel| travel.numbers(device, buffer, self.sent as u64, new)) {
                Some(commands) => self.on_the_way.push(commands),
                None => queue.write_buffer(buffer, self.sent as u64, new),
            }
            self.sent = self.bytes.len();
        }
    }

    /// Send the rest, and take the commands that have to be submitted before those that use it.
    pub(crate) fn finish(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, travel: Option<&mut Travel>) -> Vec<wgpu::CommandBuffer> {
        self.send(device, queue, travel);
        std::mem::take(&mut self.on_the_way)
    }

    /// Begin again, once everything that uses the numbers was submitted.
    pub(crate) fn start_frame(&mut self) {
        self.current = 0;
        self.bytes.clear();
        self.sent = 0;
    }
}

type Ready = Arc<Mutex<Vec<(wgpu::Buffer, u64)>>>;

/// The buffers pictures and numbers travel to the card in.
#[derive(Default)]
pub(crate) struct Travel {
    /// Mapped, and empty again.
    ready: Ready,
    /// Used by commands that are not submitted yet.
    used: Vec<(wgpu::Buffer, u64)>,
}

impl Travel {
    const KEEP: usize = 16;
    const KEEP_BYTES: u64 = 256 << 20;

    /// The commands that put `bytes`, a `w`×`h` picture, into the corner of `texture`.
    pub(crate) fn picture(&mut self, device: &wgpu::Device, texture: &wgpu::Texture, (w, h): (u32, u32), bytes: &[u8], bpp: u32) -> Option<wgpu::CommandBuffer> {
        let row = w.checked_mul(bpp)?;
        let padded = row.checked_next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT)?;
        let size = u64::from(padded) * u64::from(h);
        if size == 0 || size > device.limits().max_buffer_size {
            return None;
        }
        let (buffer, capacity) = self.take(device, size);
        {
            let mut view = buffer.get_mapped_range_mut(0..size).ok()?;
            for (y, line) in bytes.chunks_exact(row as usize).take(h as usize).enumerate() {
                let start = y * padded as usize;
                view.slice(start..start + row as usize).copy_from_slice(line);
            }
        }
        buffer.unmap();
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("picture") });
        enc.copy_buffer_to_texture(
            wgpu::TexelCopyBufferInfo { buffer: &buffer, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(padded), rows_per_image: Some(h) } },
            texture.as_image_copy(),
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        self.used.push((buffer, capacity));
        Some(enc.finish())
    }

    /// The commands that put `bytes` into `to` at `offset`, both multiples of 4.
    fn numbers(&mut self, device: &wgpu::Device, to: &wgpu::Buffer, offset: u64, bytes: &[u8]) -> Option<wgpu::CommandBuffer> {
        let size = bytes.len() as u64;
        let (buffer, capacity) = self.take(device, size);
        buffer.get_mapped_range_mut(0..size).ok()?.copy_from_slice(bytes);
        buffer.unmap();
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("numbers") });
        enc.copy_buffer_to_buffer(&buffer, 0, to, offset, size);
        self.used.push((buffer, capacity));
        Some(enc.finish())
    }

    fn take(&self, device: &wgpu::Device, size: u64) -> (wgpu::Buffer, u64) {
        let mut ready = self.ready.lock().unwrap_or_else(PoisonError::into_inner);
        let fits = ready.iter().enumerate().filter(|(_, (_, have))| *have >= size).min_by_key(|(_, (_, have))| *have).map(|(i, _)| i);
        if let Some(i) = fits {
            return ready.swap_remove(i);
        }
        let capacity = size.next_multiple_of(1 << 20).min(device.limits().max_buffer_size);
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("picture"),
            size: capacity,
            usage: wgpu::BufferUsages::MAP_WRITE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: true,
        });
        (buffer, capacity)
    }

    /// The commands went to the card: have the buffers back as soon as it is done with them.
    pub(crate) fn submitted(&mut self) {
        for (buffer, capacity) in self.used.drain(..) {
            let (ready, same) = (self.ready.clone(), buffer.clone());
            buffer.map_async(wgpu::MapMode::Write, .., move |mapped| {
                let mut ready = ready.lock().unwrap_or_else(PoisonError::into_inner);
                let held: u64 = ready.iter().map(|(_, size)| size).sum();
                if mapped.is_ok() && ready.len() < Self::KEEP && held + capacity <= Self::KEEP_BYTES {
                    ready.push((same, capacity));
                }
            });
        }
    }
}
