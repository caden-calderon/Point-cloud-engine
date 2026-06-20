//! Shared point rendering pipeline.

use std::num::NonZeroU64;

use bytemuck::{Pod, Zeroable};
use glam::Mat4;
use point_core::PointCloudFrame;
use wgpu::util::DeviceExt;

use crate::point::{GpuPoint, POINT_QUAD_VERTICES, QuadVertex};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorMode {
    Source = 0,
    Depth = 1,
    PixelId = 2,
}

impl ColorMode {
    pub fn next(self) -> Self {
        match self {
            Self::Source => Self::Depth,
            Self::Depth => Self::PixelId,
            Self::PixelId => Self::Source,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Source => "source",
            Self::Depth => "depth",
            Self::PixelId => "pixel-id",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderControls {
    pub point_size_px: f32,
    pub near_meters: f32,
    pub far_meters: f32,
    pub color_mode: ColorMode,
}

impl Default for RenderControls {
    fn default() -> Self {
        Self {
            point_size_px: 5.0,
            near_meters: 0.5,
            far_meters: 4.5,
            color_mode: ColorMode::Source,
        }
    }
}

impl RenderControls {
    pub fn clamp(mut self) -> Self {
        self.point_size_px = self.point_size_px.clamp(1.0, 64.0);
        self.near_meters = self.near_meters.clamp(0.05, 20.0);
        self.far_meters = self.far_meters.clamp(self.near_meters + 0.05, 50.0);
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenderStats {
    pub point_count: u32,
    pub point_capacity: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct RenderUniforms {
    view_proj: [[f32; 4]; 4],
    point_size_px: f32,
    color_mode: u32,
    near_meters: f32,
    far_meters: f32,
    viewport_size: [f32; 2],
    _pad: [f32; 2],
}

impl RenderUniforms {
    fn new(width: u32, height: u32, controls: RenderControls) -> Self {
        let width = width.max(1);
        let height = height.max(1);
        let aspect = width as f32 / height as f32;
        let view_proj = Mat4::perspective_rh(48_f32.to_radians(), aspect, 0.05, 64.0);
        let controls = controls.clamp();

        Self {
            view_proj: view_proj.to_cols_array_2d(),
            point_size_px: controls.point_size_px,
            color_mode: controls.color_mode as u32,
            near_meters: controls.near_meters,
            far_meters: controls.far_meters,
            viewport_size: [width as f32, height as f32],
            _pad: [0.0; 2],
        }
    }
}

pub struct PointRenderPipeline {
    pipeline: wgpu::RenderPipeline,
    uniform_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    quad_vertex_buffer: wgpu::Buffer,
    point_buffer: wgpu::Buffer,
    point_capacity: usize,
    point_count: u32,
}

impl PointRenderPipeline {
    pub fn new(device: &wgpu::Device, target_format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::include_wgsl!("shader.wgsl"));
        let uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("pce.render.uniforms"),
            contents: bytemuck::bytes_of(&RenderUniforms::new(1, 1, RenderControls::default())),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("pce.render.bind_group_layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: NonZeroU64::new(size_of::<RenderUniforms>() as u64),
                },
                count: None,
            }],
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("pce.render.bind_group"),
            layout: &bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("pce.render.pipeline_layout"),
            bind_group_layouts: &[&bind_group_layout],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("pce.render.point_sprites"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[QuadVertex::layout(), GpuPoint::layout()],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: target_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let quad_vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("pce.render.quad_vertices"),
            contents: bytemuck::cast_slice(&POINT_QUAD_VERTICES),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let point_buffer = create_point_buffer(device, 1);

        Self {
            pipeline,
            uniform_buffer,
            bind_group,
            quad_vertex_buffer,
            point_buffer,
            point_capacity: 1,
            point_count: 0,
        }
    }

    pub fn update_uniforms(
        &self,
        queue: &wgpu::Queue,
        width: u32,
        height: u32,
        controls: RenderControls,
    ) {
        let uniforms = RenderUniforms::new(width, height, controls);
        queue.write_buffer(&self.uniform_buffer, 0, bytemuck::bytes_of(&uniforms));
    }

    pub fn upload_points(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &PointCloudFrame,
    ) -> RenderStats {
        let points = GpuPoint::from_point_frame(frame);
        let required_capacity = points.len().max(1);
        if required_capacity > self.point_capacity {
            self.point_buffer = create_point_buffer(device, required_capacity.next_power_of_two());
            self.point_capacity = required_capacity.next_power_of_two();
        }

        if !points.is_empty() {
            queue.write_buffer(&self.point_buffer, 0, bytemuck::cast_slice(&points));
        }

        self.point_count = points.len().min(u32::MAX as usize) as u32;

        RenderStats {
            point_count: self.point_count,
            point_capacity: self.point_capacity,
        }
    }

    pub fn render(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        clear_color: wgpu::Color,
    ) {
        let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("pce.render.pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(clear_color),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });

        render_pass.set_pipeline(&self.pipeline);
        render_pass.set_bind_group(0, &self.bind_group, &[]);
        render_pass.set_vertex_buffer(0, self.quad_vertex_buffer.slice(..));
        render_pass.set_vertex_buffer(1, self.point_buffer.slice(..));
        render_pass.draw(0..POINT_QUAD_VERTICES.len() as u32, 0..self.point_count);
    }
}

fn create_point_buffer(device: &wgpu::Device, capacity: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("pce.render.point_instances"),
        size: (capacity * size_of::<GpuPoint>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}
