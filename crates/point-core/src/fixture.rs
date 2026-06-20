use std::f32::consts::TAU;

use crate::frame::{
    CameraIntrinsics, ColorFrame, ColorRegistration, CoordinateSpace, DepthFrame,
    DepthInvalidPolicy, FrameDimensions, FrameHeader, FrameId, FrameTimestamp, RgbdFrame,
};

#[derive(Clone, Debug, PartialEq)]
pub struct FixtureConfig {
    pub dimensions: FrameDimensions,
    pub frame_count: u64,
    pub source_id: String,
}

impl Default for FixtureConfig {
    fn default() -> Self {
        Self {
            dimensions: FrameDimensions {
                width: 192,
                height: 144,
            },
            frame_count: 180,
            source_id: "generated-silhouette-v1".to_string(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct GeneratedFixtureSource {
    config: FixtureConfig,
    intrinsics: CameraIntrinsics,
}

impl GeneratedFixtureSource {
    pub fn new(config: FixtureConfig) -> Result<Self, crate::frame::FrameError> {
        let width = config.dimensions.width as f32;
        let height = config.dimensions.height as f32;
        let intrinsics = CameraIntrinsics::new(
            config.dimensions,
            width * 0.92,
            height * 1.08,
            width * 0.5,
            height * 0.5,
        )?;

        Ok(Self { config, intrinsics })
    }

    pub fn config(&self) -> &FixtureConfig {
        &self.config
    }

    pub fn intrinsics(&self) -> CameraIntrinsics {
        self.intrinsics
    }

    pub fn frame(&self, frame_index: u64) -> Result<RgbdFrame, crate::frame::FrameError> {
        let dimensions = self.config.dimensions;
        let t = (frame_index % self.config.frame_count.max(1)) as f32
            / self.config.frame_count.max(1) as f32;

        let header = FrameHeader::new(
            self.config.source_id.clone(),
            FrameId(frame_index),
            FrameTimestamp::from_frame_index(frame_index, 60),
            CoordinateSpace::GeneratedDepthCameraMeters,
        );

        let mut depth = vec![0.0; dimensions.pixel_count()];
        let mut rgba = vec![0; dimensions.pixel_count() * 4];

        let center_x = 0.5 + 0.16 * (t * TAU).sin();
        let center_y = 0.54 + 0.04 * (t * TAU * 2.0).cos();
        let arm_phase = (t * TAU).cos();

        for y in 0..dimensions.height {
            for x in 0..dimensions.width {
                let index = dimensions.pixel_index(x, y).expect("loop stays in bounds");
                let u = (x as f32 + 0.5) / dimensions.width as f32;
                let v = (y as f32 + 0.5) / dimensions.height as f32;

                let torso = ellipse(u, v, center_x, center_y, 0.18, 0.31);
                let head = ellipse(u, v, center_x, center_y - 0.32, 0.095, 0.12);
                let left_arm = capsule_band(
                    u,
                    v,
                    center_x - 0.18,
                    center_y - 0.04,
                    center_x - 0.36,
                    center_y - 0.12 + arm_phase * 0.07,
                    0.045,
                );
                let right_arm = capsule_band(
                    u,
                    v,
                    center_x + 0.18,
                    center_y - 0.04,
                    center_x + 0.36,
                    center_y - 0.12 - arm_phase * 0.07,
                    0.045,
                );
                let inside = torso || head || left_arm || right_arm;

                let rgba_index = index * 4;
                if inside {
                    let ripple = ((u * 9.0 + v * 5.0 + t * TAU).sin() + 1.0) * 0.5;
                    let meters = 1.55 + 0.28 * (u - center_x) + 0.08 * ripple;
                    depth[index] = meters;

                    rgba[rgba_index] = (56.0 + 76.0 * ripple) as u8;
                    rgba[rgba_index + 1] = (176.0 + 64.0 * (1.0 - v)) as u8;
                    rgba[rgba_index + 2] = (214.0 + 35.0 * ripple) as u8;
                    rgba[rgba_index + 3] = 255;
                } else {
                    depth[index] = 0.0;
                    rgba[rgba_index] = 7;
                    rgba[rgba_index + 1] = 9;
                    rgba[rgba_index + 2] = 13;
                    rgba[rgba_index + 3] = 255;
                }
            }
        }

        let depth = DepthFrame::new_f32_meters(
            header.clone(),
            self.intrinsics,
            DepthInvalidPolicy::NonFiniteOrNonPositive,
            depth,
        )?;
        let color = ColorFrame::new_rgba8_srgb(
            header,
            dimensions,
            ColorRegistration::GeneratedRegistered,
            rgba,
        )?;

        RgbdFrame::new(depth, color)
    }
}

fn ellipse(u: f32, v: f32, cx: f32, cy: f32, rx: f32, ry: f32) -> bool {
    let x = (u - cx) / rx;
    let y = (v - cy) / ry;
    x * x + y * y <= 1.0
}

fn capsule_band(u: f32, v: f32, ax: f32, ay: f32, bx: f32, by: f32, radius: f32) -> bool {
    let ab_x = bx - ax;
    let ab_y = by - ay;
    let ap_x = u - ax;
    let ap_y = v - ay;
    let ab_len_sq = ab_x * ab_x + ab_y * ab_y;
    if ab_len_sq <= f32::EPSILON {
        return ellipse(u, v, ax, ay, radius, radius);
    }

    let t = ((ap_x * ab_x + ap_y * ab_y) / ab_len_sq).clamp(0.0, 1.0);
    let closest_x = ax + ab_x * t;
    let closest_y = ay + ab_y * t;
    let dx = u - closest_x;
    let dy = v - closest_y;

    dx * dx + dy * dy <= radius * radius
}
