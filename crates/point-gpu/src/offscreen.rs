//! Offscreen rendering entry points.

use std::path::Path;
use std::sync::mpsc;

use image::{ImageBuffer, Rgba};
use point_core::PointCloudFrame;
use thiserror::Error;

use crate::renderer::{PointRenderPipeline, RenderControls, RenderStats};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OffscreenRenderStats {
    pub width: u32,
    pub height: u32,
    pub render_stats: RenderStats,
    pub nonblack_pixels: u32,
}

pub async fn render_points_to_png(
    frame: &PointCloudFrame,
    controls: RenderControls,
    width: u32,
    height: u32,
    output_path: impl AsRef<Path>,
) -> Result<OffscreenRenderStats, OffscreenRenderError> {
    let width = width.max(1);
    let height = height.max(1);
    let instance = wgpu::Instance::default();
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
        })
        .await?;
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor {
            label: Some("pce.offscreen.device"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            memory_hints: wgpu::MemoryHints::Performance,
            trace: wgpu::Trace::Off,
        })
        .await?;

    let target_format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("pce.offscreen.target"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: target_format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let texture_view = texture.create_view(&wgpu::TextureViewDescriptor::default());

    let mut pipeline = PointRenderPipeline::new(&device, target_format);
    let render_stats = pipeline.upload_points(&device, &queue, frame);
    pipeline.update_uniforms(&queue, width, height, controls);

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("pce.offscreen.encoder"),
    });
    pipeline.render(
        &mut encoder,
        &texture_view,
        wgpu::Color {
            r: 0.005,
            g: 0.007,
            b: 0.010,
            a: 1.0,
        },
    );

    let bytes_per_pixel = 4;
    let unpadded_bytes_per_row = width * bytes_per_pixel;
    let padded_bytes_per_row = align_to(unpadded_bytes_per_row, wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let output_buffer_size = padded_bytes_per_row as u64 * height as u64;
    let output_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("pce.offscreen.readback"),
        size: output_buffer_size,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &output_buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded_bytes_per_row),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );

    queue.submit(Some(encoder.finish()));

    let buffer_slice = output_buffer.slice(..);
    let (sender, receiver) = mpsc::channel();
    buffer_slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = sender.send(result);
    });
    device.poll(wgpu::PollType::Wait)?;
    receiver
        .recv()
        .map_err(|_| OffscreenRenderError::ReadbackChannelClosed)??;

    let mapped = buffer_slice.get_mapped_range();
    let mut pixels = vec![0; (width * height * bytes_per_pixel) as usize];
    for row in 0..height as usize {
        let source_offset = row * padded_bytes_per_row as usize;
        let target_offset = row * unpadded_bytes_per_row as usize;
        pixels[target_offset..target_offset + unpadded_bytes_per_row as usize].copy_from_slice(
            &mapped[source_offset..source_offset + unpadded_bytes_per_row as usize],
        );
    }
    drop(mapped);
    output_buffer.unmap();

    let nonblack_pixels = pixels
        .chunks_exact(4)
        .filter(|rgba| rgba[0] > 32 || rgba[1] > 32 || rgba[2] > 32)
        .count()
        .min(u32::MAX as usize) as u32;

    let image = ImageBuffer::<Rgba<u8>, Vec<u8>>::from_raw(width, height, pixels)
        .ok_or(OffscreenRenderError::InvalidImageBuffer)?;
    if let Some(parent) = output_path.as_ref().parent() {
        std::fs::create_dir_all(parent)?;
    }
    image.save(output_path)?;

    Ok(OffscreenRenderStats {
        width,
        height,
        render_stats,
        nonblack_pixels,
    })
}

fn align_to(value: u32, alignment: u32) -> u32 {
    value.div_ceil(alignment) * alignment
}

#[derive(Debug, Error)]
pub enum OffscreenRenderError {
    #[error("requesting a WGPU adapter failed: {0}")]
    RequestAdapter(#[from] wgpu::RequestAdapterError),
    #[error("requesting a WGPU device failed: {0}")]
    RequestDevice(#[from] wgpu::RequestDeviceError),
    #[error("polling WGPU device failed: {0}")]
    Poll(#[from] wgpu::PollError),
    #[error("GPU readback failed: {0}")]
    Readback(#[from] wgpu::BufferAsyncError),
    #[error("GPU readback channel closed")]
    ReadbackChannelClosed,
    #[error("rendered bytes did not form a valid image buffer")]
    InvalidImageBuffer,
    #[error("writing PNG failed: {0}")]
    Image(#[from] image::ImageError),
    #[error("filesystem error while writing PNG: {0}")]
    Io(#[from] std::io::Error),
}
