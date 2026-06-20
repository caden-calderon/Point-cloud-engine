use thiserror::Error;

use crate::frame::{CoordinateSpace, DepthSemantics, FrameHeader, RgbdFrame};
use crate::point::PointCloudFrame;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClipRange {
    pub near_meters: f32,
    pub far_meters: f32,
}

impl ClipRange {
    pub fn new(near_meters: f32, far_meters: f32) -> Result<Self, GeometryError> {
        if !near_meters.is_finite() || !far_meters.is_finite() {
            return Err(GeometryError::InvalidClipRange {
                near_meters,
                far_meters,
            });
        }

        if near_meters <= 0.0 || far_meters <= near_meters {
            return Err(GeometryError::InvalidClipRange {
                near_meters,
                far_meters,
            });
        }

        Ok(Self {
            near_meters,
            far_meters,
        })
    }

    pub fn contains(self, depth_meters: f32) -> bool {
        depth_meters >= self.near_meters && depth_meters <= self.far_meters
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnprojectionOptions {
    pub clip: ClipRange,
    pub target_space: CoordinateSpace,
}

impl Default for UnprojectionOptions {
    fn default() -> Self {
        Self {
            clip: ClipRange {
                near_meters: 0.5,
                far_meters: 4.5,
            },
            target_space: CoordinateSpace::EngineWorld,
        }
    }
}

pub fn unproject_depth_pixel(
    pixel_x: u32,
    pixel_y: u32,
    depth_meters: f32,
    intrinsics: &crate::frame::CameraIntrinsics,
) -> Option<[f32; 3]> {
    if !depth_meters.is_finite() || depth_meters <= 0.0 {
        return None;
    }

    let x = ((pixel_x as f32 + 0.5 - intrinsics.cx) / intrinsics.fx) * depth_meters;
    let y = ((pixel_y as f32 + 0.5 - intrinsics.cy) / intrinsics.fy) * depth_meters;

    Some([x, y, depth_meters])
}

pub fn camera_to_engine_world(camera_xyz: [f32; 3]) -> [f32; 3] {
    [camera_xyz[0], -camera_xyz[1], -camera_xyz[2]]
}

pub fn stable_pixel_id(pixel_x: u32, pixel_y: u32, width: u32) -> u64 {
    pixel_y as u64 * width as u64 + pixel_x as u64
}

pub fn rgbd_to_point_cloud(
    rgbd: &RgbdFrame,
    options: UnprojectionOptions,
) -> Result<PointCloudFrame, GeometryError> {
    if rgbd.depth.semantics != DepthSemantics::MetersCameraDepth {
        return Err(GeometryError::UnsupportedDepthSemantics);
    }

    let dimensions = rgbd.dimensions();
    let mut output = PointCloudFrame::with_capacity(
        FrameHeader {
            coordinate_space: options.target_space,
            ..rgbd.depth.header.clone()
        },
        options.target_space,
        dimensions.pixel_count(),
    );

    for y in 0..dimensions.height {
        for x in 0..dimensions.width {
            let index = dimensions.pixel_index(x, y).expect("loop stays in bounds");
            let depth = rgbd.depth.depth_meters()[index];

            if rgbd.depth.invalid_policy.is_invalid(depth) || !options.clip.contains(depth) {
                continue;
            }

            let Some(camera_xyz) = unproject_depth_pixel(x, y, depth, &rgbd.depth.intrinsics)
            else {
                continue;
            };

            let position = match options.target_space {
                CoordinateSpace::KinectDepthCameraMeters
                | CoordinateSpace::GeneratedDepthCameraMeters => camera_xyz,
                CoordinateSpace::EngineWorld => camera_to_engine_world(camera_xyz),
                CoordinateSpace::ViewSpace | CoordinateSpace::ClipSpace => {
                    return Err(GeometryError::UnsupportedTargetSpace(options.target_space));
                }
            };

            let color = rgbd
                .color
                .rgba_at(x, y)
                .expect("RGBD construction guarantees matching dimensions");

            output
                .push(position, color, stable_pixel_id(x, y, dimensions.width))
                .expect("output capacity is full raster pixel count");
        }
    }

    Ok(output)
}

#[derive(Debug, Error)]
pub enum GeometryError {
    #[error("invalid clip range: near={near_meters}, far={far_meters}")]
    InvalidClipRange { near_meters: f32, far_meters: f32 },
    #[error("unsupported depth semantics")]
    UnsupportedDepthSemantics,
    #[error("unsupported unprojection target space: {0:?}")]
    UnsupportedTargetSpace(CoordinateSpace),
}

#[cfg(test)]
mod tests {
    use crate::fixture::{FixtureConfig, GeneratedFixtureSource};
    use crate::frame::{
        CameraIntrinsics, ColorFrame, ColorRegistration, CoordinateSpace, DepthFrame,
        DepthInvalidPolicy, FrameDimensions, FrameHeader, FrameId, FrameTimestamp, RgbdFrame,
    };

    use super::*;

    #[test]
    fn unprojects_metric_depth_using_pixel_centers() {
        let dimensions = FrameDimensions::new(4, 4).unwrap();
        let intrinsics = CameraIntrinsics::new(dimensions, 2.0, 4.0, 1.5, 1.5).unwrap();

        assert_eq!(
            unproject_depth_pixel(1, 1, 2.0, &intrinsics),
            Some([0.0, 0.0, 2.0])
        );
        assert_eq!(
            unproject_depth_pixel(2, 1, 2.0, &intrinsics),
            Some([1.0, 0.0, 2.0])
        );
        assert_eq!(
            unproject_depth_pixel(1, 2, 2.0, &intrinsics),
            Some([0.0, 0.5, 2.0])
        );
    }

    #[test]
    fn converts_kinect_camera_space_to_engine_world() {
        assert_eq!(camera_to_engine_world([1.0, 2.0, 3.0]), [1.0, -2.0, -3.0]);
    }

    #[test]
    fn rejects_invalid_and_clipped_depths_when_building_points() {
        let dimensions = FrameDimensions::new(3, 1).unwrap();
        let intrinsics = CameraIntrinsics::new(dimensions, 3.0, 3.0, 1.5, 0.5).unwrap();
        let header = FrameHeader::new(
            "test",
            FrameId(0),
            FrameTimestamp::ZERO,
            CoordinateSpace::GeneratedDepthCameraMeters,
        );
        let depth = DepthFrame::new_f32_meters(
            header.clone(),
            intrinsics,
            DepthInvalidPolicy::NonFiniteOrNonPositive,
            vec![0.0, 1.25, 9.0],
        )
        .unwrap();
        let color = ColorFrame::new_rgba8_srgb(
            header,
            dimensions,
            ColorRegistration::RegisteredToDepthGrid,
            vec![255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255],
        )
        .unwrap();
        let rgbd = RgbdFrame::new(depth, color).unwrap();
        let points = rgbd_to_point_cloud(
            &rgbd,
            UnprojectionOptions {
                clip: ClipRange::new(1.0, 2.0).unwrap(),
                target_space: CoordinateSpace::EngineWorld,
            },
        )
        .unwrap();

        assert_eq!(points.count(), 1);
        assert_eq!(points.active_ids(), &[1]);
        assert_eq!(points.active_colors(), &[[0, 255, 0, 255]]);
        assert_eq!(points.active_positions()[0][2], -1.25);
    }

    #[test]
    fn stable_pixel_ids_are_row_major() {
        assert_eq!(stable_pixel_id(0, 0, 10), 0);
        assert_eq!(stable_pixel_id(4, 2, 10), 24);
    }

    #[test]
    fn fixture_generates_repeatable_metric_points() {
        let source = GeneratedFixtureSource::new(FixtureConfig {
            dimensions: FrameDimensions::new(32, 24).unwrap(),
            frame_count: 8,
            source_id: "fixture-test".to_string(),
        })
        .unwrap();
        let first = source.frame(3).unwrap();
        let second = source.frame(3).unwrap();

        assert_eq!(first.depth.depth_meters(), second.depth.depth_meters());
        assert_eq!(first.color.rgba(), second.color.rgba());

        let points = rgbd_to_point_cloud(&first, UnprojectionOptions::default()).unwrap();
        assert!(points.count() > 0);
        assert!(points.count() < first.dimensions().pixel_count());
    }
}
