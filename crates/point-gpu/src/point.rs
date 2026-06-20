//! GPU point buffer types.

use bytemuck::{Pod, Zeroable};
use point_core::PointCloudFrame;

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct QuadVertex {
    pub corner: [f32; 2],
}

impl QuadVertex {
    pub const ATTRIBUTES: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![0 => Float32x2];

    pub fn layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: size_of::<Self>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &Self::ATTRIBUTES,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct GpuPoint {
    pub position: [f32; 3],
    pub color: [f32; 4],
    pub id: u32,
}

impl GpuPoint {
    pub const ATTRIBUTES: [wgpu::VertexAttribute; 3] =
        wgpu::vertex_attr_array![1 => Float32x3, 2 => Float32x4, 3 => Uint32];

    pub fn layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: size_of::<Self>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &Self::ATTRIBUTES,
        }
    }

    pub fn from_point_frame(frame: &PointCloudFrame) -> Vec<Self> {
        frame
            .active_positions()
            .iter()
            .zip(frame.active_colors())
            .zip(frame.active_ids())
            .map(|((position, color), id)| Self {
                position: *position,
                color: [
                    color[0] as f32 / 255.0,
                    color[1] as f32 / 255.0,
                    color[2] as f32 / 255.0,
                    color[3] as f32 / 255.0,
                ],
                id: (*id).min(u32::MAX as u64) as u32,
            })
            .collect()
    }
}

pub const POINT_QUAD_VERTICES: [QuadVertex; 6] = [
    QuadVertex {
        corner: [-0.5, -0.5],
    },
    QuadVertex {
        corner: [0.5, -0.5],
    },
    QuadVertex { corner: [0.5, 0.5] },
    QuadVertex {
        corner: [-0.5, -0.5],
    },
    QuadVertex { corner: [0.5, 0.5] },
    QuadVertex {
        corner: [-0.5, 0.5],
    },
];

#[cfg(test)]
mod tests {
    use point_core::{CoordinateSpace, FrameHeader, FrameId, FrameTimestamp, PointCloudFrame};

    use super::*;

    #[test]
    fn converts_active_point_prefix_to_gpu_points() {
        let header = FrameHeader::new(
            "gpu-test",
            FrameId(0),
            FrameTimestamp::ZERO,
            CoordinateSpace::GeneratedDepthCameraMeters,
        );
        let mut frame = PointCloudFrame::with_capacity(header, CoordinateSpace::EngineWorld, 4);
        frame
            .push([1.0, 2.0, -3.0], [0, 128, 255, 255], 42)
            .unwrap();

        let gpu_points = GpuPoint::from_point_frame(&frame);

        assert_eq!(gpu_points.len(), 1);
        assert_eq!(gpu_points[0].position, [1.0, 2.0, -3.0]);
        assert_eq!(gpu_points[0].id, 42);
        assert_eq!(gpu_points[0].color[0], 0.0);
        assert!((gpu_points[0].color[1] - 128.0 / 255.0).abs() < f32::EPSILON);
        assert_eq!(gpu_points[0].color[2], 1.0);
    }
}
