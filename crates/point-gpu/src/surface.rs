//! Window surface rendering helpers.

use std::sync::Arc;

use point_core::PointCloudFrame;
use thiserror::Error;
use winit::dpi::PhysicalSize;
use winit::window::Window;

use crate::renderer::{PointRenderPipeline, RenderControls, RenderStats};

pub struct SurfaceRenderer {
    surface: wgpu::Surface<'static>,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    size: PhysicalSize<u32>,
    pipeline: PointRenderPipeline,
}

impl SurfaceRenderer {
    pub async fn new(
        window: Arc<Window>,
        initial_frame: &PointCloudFrame,
        controls: RenderControls,
    ) -> Result<Self, SurfaceRendererError> {
        let size = window.inner_size();
        let instance = wgpu::Instance::default();
        let surface = instance.create_surface(window)?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await?;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("pce.surface.device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                memory_hints: wgpu::MemoryHints::Performance,
                trace: wgpu::Trace::Off,
            })
            .await?;

        let capabilities = surface.get_capabilities(&adapter);
        let format = capabilities
            .formats
            .iter()
            .copied()
            .find(wgpu::TextureFormat::is_srgb)
            .unwrap_or(capabilities.formats[0]);
        let present_mode = capabilities
            .present_modes
            .iter()
            .copied()
            .find(|mode| *mode == wgpu::PresentMode::AutoVsync)
            .unwrap_or(wgpu::PresentMode::Fifo);
        let alpha_mode = capabilities.alpha_modes[0];

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode,
            desired_maximum_frame_latency: 2,
            alpha_mode,
            view_formats: vec![format],
        };
        surface.configure(&device, &config);

        let mut pipeline = PointRenderPipeline::new(&device, format);
        pipeline.upload_points(&device, &queue, initial_frame);
        pipeline.update_uniforms(&queue, config.width, config.height, controls);

        Ok(Self {
            surface,
            device,
            queue,
            config,
            size,
            pipeline,
        })
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>, controls: RenderControls) {
        if size.width == 0 || size.height == 0 {
            return;
        }

        self.size = size;
        self.config.width = size.width;
        self.config.height = size.height;
        self.surface.configure(&self.device, &self.config);
        self.pipeline
            .update_uniforms(&self.queue, self.config.width, self.config.height, controls);
    }

    pub fn upload_points(&mut self, frame: &PointCloudFrame) -> RenderStats {
        self.pipeline
            .upload_points(&self.device, &self.queue, frame)
    }

    pub fn update_controls(&self, controls: RenderControls) {
        self.pipeline
            .update_uniforms(&self.queue, self.config.width, self.config.height, controls);
    }

    pub fn render(&mut self) -> Result<(), wgpu::SurfaceError> {
        let frame = self.surface.get_current_texture()?;
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("pce.surface.encoder"),
            });

        self.pipeline.render(
            &mut encoder,
            &view,
            wgpu::Color {
                r: 0.005,
                g: 0.007,
                b: 0.010,
                a: 1.0,
            },
        );

        self.queue.submit(Some(encoder.finish()));
        frame.present();

        Ok(())
    }

    pub fn size(&self) -> PhysicalSize<u32> {
        self.size
    }
}

#[derive(Debug, Error)]
pub enum SurfaceRendererError {
    #[error("creating WGPU surface failed: {0}")]
    CreateSurface(#[from] wgpu::CreateSurfaceError),
    #[error("requesting WGPU adapter failed: {0}")]
    RequestAdapter(#[from] wgpu::RequestAdapterError),
    #[error("requesting WGPU device failed: {0}")]
    RequestDevice(#[from] wgpu::RequestDeviceError),
}
