use std::fmt;

use thiserror::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FrameId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FrameTimestamp {
    monotonic_ns: u64,
}

impl FrameTimestamp {
    pub const ZERO: Self = Self { monotonic_ns: 0 };

    pub const fn from_nanos(monotonic_ns: u64) -> Self {
        Self { monotonic_ns }
    }

    pub fn from_frame_index(frame_index: u64, fps: u32) -> Self {
        let fps = fps.max(1) as u64;
        Self {
            monotonic_ns: frame_index.saturating_mul(1_000_000_000 / fps),
        }
    }

    pub const fn as_nanos(self) -> u64 {
        self.monotonic_ns
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CoordinateSpace {
    KinectDepthCameraMeters,
    GeneratedDepthCameraMeters,
    EngineWorld,
    ViewSpace,
    ClipSpace,
}

impl CoordinateSpace {
    pub const fn label(self) -> &'static str {
        match self {
            Self::KinectDepthCameraMeters => "kinect_depth_camera_meters",
            Self::GeneratedDepthCameraMeters => "generated_depth_camera_meters",
            Self::EngineWorld => "engine_world",
            Self::ViewSpace => "view_space",
            Self::ClipSpace => "clip_space",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrameHeader {
    pub schema_version: u16,
    pub source_id: String,
    pub frame_id: FrameId,
    pub timestamp: FrameTimestamp,
    pub coordinate_space: CoordinateSpace,
}

impl FrameHeader {
    pub fn new(
        source_id: impl Into<String>,
        frame_id: FrameId,
        timestamp: FrameTimestamp,
        coordinate_space: CoordinateSpace,
    ) -> Self {
        Self {
            schema_version: 1,
            source_id: source_id.into(),
            frame_id,
            timestamp,
            coordinate_space,
        }
    }

    pub fn with_coordinate_space(&self, coordinate_space: CoordinateSpace) -> Self {
        Self {
            coordinate_space,
            ..self.clone()
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FrameDimensions {
    pub width: u32,
    pub height: u32,
}

impl FrameDimensions {
    pub fn new(width: u32, height: u32) -> Result<Self, FrameError> {
        if width == 0 || height == 0 {
            return Err(FrameError::EmptyDimensions { width, height });
        }

        Ok(Self { width, height })
    }

    pub fn pixel_count(self) -> usize {
        self.width as usize * self.height as usize
    }

    pub fn pixel_index(self, x: u32, y: u32) -> Option<usize> {
        if x < self.width && y < self.height {
            Some(y as usize * self.width as usize + x as usize)
        } else {
            None
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraIntrinsics {
    pub dimensions: FrameDimensions,
    pub fx: f32,
    pub fy: f32,
    pub cx: f32,
    pub cy: f32,
}

impl CameraIntrinsics {
    pub fn new(
        dimensions: FrameDimensions,
        fx: f32,
        fy: f32,
        cx: f32,
        cy: f32,
    ) -> Result<Self, FrameError> {
        if !fx.is_finite() || !fy.is_finite() || fx <= 0.0 || fy <= 0.0 {
            return Err(FrameError::InvalidIntrinsics(
                "fx and fy must be finite positive values",
            ));
        }

        if !cx.is_finite() || !cy.is_finite() {
            return Err(FrameError::InvalidIntrinsics(
                "cx and cy must be finite values",
            ));
        }

        Ok(Self {
            dimensions,
            fx,
            fy,
            cx,
            cy,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DepthSemantics {
    MetersCameraDepth,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DepthFormat {
    F32Meters,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DepthInvalidPolicy {
    NonFiniteOrNonPositive,
    Sentinel(f32),
}

impl DepthInvalidPolicy {
    pub fn is_invalid(self, value: f32) -> bool {
        match self {
            Self::NonFiniteOrNonPositive => !value.is_finite() || value <= 0.0,
            Self::Sentinel(sentinel) => {
                !value.is_finite() || value <= 0.0 || value.to_bits() == sentinel.to_bits()
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColorFormat {
    Rgba8Srgb,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColorRegistration {
    RegisteredToDepthGrid,
    GeneratedRegistered,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DepthFrame {
    pub header: FrameHeader,
    pub dimensions: FrameDimensions,
    pub format: DepthFormat,
    pub semantics: DepthSemantics,
    pub intrinsics: CameraIntrinsics,
    pub invalid_policy: DepthInvalidPolicy,
    depth_meters: Vec<f32>,
}

impl DepthFrame {
    pub fn new_f32_meters(
        header: FrameHeader,
        intrinsics: CameraIntrinsics,
        invalid_policy: DepthInvalidPolicy,
        depth_meters: Vec<f32>,
    ) -> Result<Self, FrameError> {
        let dimensions = intrinsics.dimensions;
        validate_len("depth_meters", dimensions.pixel_count(), depth_meters.len())?;

        Ok(Self {
            header,
            dimensions,
            format: DepthFormat::F32Meters,
            semantics: DepthSemantics::MetersCameraDepth,
            intrinsics,
            invalid_policy,
            depth_meters,
        })
    }

    pub fn depth_meters(&self) -> &[f32] {
        &self.depth_meters
    }

    pub fn depth_at(&self, x: u32, y: u32) -> Option<f32> {
        self.dimensions
            .pixel_index(x, y)
            .map(|index| self.depth_meters[index])
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ColorFrame {
    pub header: FrameHeader,
    pub dimensions: FrameDimensions,
    pub format: ColorFormat,
    pub registration: ColorRegistration,
    rgba: Vec<u8>,
}

impl ColorFrame {
    pub fn new_rgba8_srgb(
        header: FrameHeader,
        dimensions: FrameDimensions,
        registration: ColorRegistration,
        rgba: Vec<u8>,
    ) -> Result<Self, FrameError> {
        validate_len("rgba", dimensions.pixel_count() * 4, rgba.len())?;

        Ok(Self {
            header,
            dimensions,
            format: ColorFormat::Rgba8Srgb,
            registration,
            rgba,
        })
    }

    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }

    pub fn rgba_at(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        let index = self.dimensions.pixel_index(x, y)? * 4;
        Some([
            self.rgba[index],
            self.rgba[index + 1],
            self.rgba[index + 2],
            self.rgba[index + 3],
        ])
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RgbdFrame {
    pub depth: DepthFrame,
    pub color: ColorFrame,
}

impl RgbdFrame {
    pub fn new(depth: DepthFrame, color: ColorFrame) -> Result<Self, FrameError> {
        if depth.dimensions != color.dimensions {
            return Err(FrameError::MismatchedDimensions {
                depth: depth.dimensions,
                color: color.dimensions,
            });
        }

        Ok(Self { depth, color })
    }

    pub fn dimensions(&self) -> FrameDimensions {
        self.depth.dimensions
    }
}

#[derive(Debug, Error)]
pub enum FrameError {
    #[error("frame dimensions must be non-zero, got {width}x{height}")]
    EmptyDimensions { width: u32, height: u32 },
    #[error("invalid camera intrinsics: {0}")]
    InvalidIntrinsics(&'static str),
    #[error("{field} length mismatch: expected {expected}, got {actual}")]
    LengthMismatch {
        field: &'static str,
        expected: usize,
        actual: usize,
    },
    #[error("RGBD dimensions differ: depth {depth}, color {color}")]
    MismatchedDimensions {
        depth: FrameDimensions,
        color: FrameDimensions,
    },
}

fn validate_len(field: &'static str, expected: usize, actual: usize) -> Result<(), FrameError> {
    if expected == actual {
        Ok(())
    } else {
        Err(FrameError::LengthMismatch {
            field,
            expected,
            actual,
        })
    }
}

impl fmt::Display for FrameDimensions {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}x{}", self.width, self.height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_frame_lengths() {
        let dimensions = FrameDimensions::new(2, 2).unwrap();
        let intrinsics = CameraIntrinsics::new(dimensions, 2.0, 2.0, 1.0, 1.0).unwrap();
        let header = FrameHeader::new(
            "test",
            FrameId(0),
            FrameTimestamp::ZERO,
            CoordinateSpace::GeneratedDepthCameraMeters,
        );

        let err = DepthFrame::new_f32_meters(
            header,
            intrinsics,
            DepthInvalidPolicy::NonFiniteOrNonPositive,
            vec![1.0, 2.0],
        )
        .unwrap_err();

        assert!(matches!(
            err,
            FrameError::LengthMismatch {
                field: "depth_meters",
                expected: 4,
                actual: 2
            }
        ));
    }

    #[test]
    fn sentinel_invalid_policy_keeps_metric_zero_invalid_too() {
        let policy = DepthInvalidPolicy::Sentinel(-999.0);

        assert!(policy.is_invalid(-999.0));
        assert!(policy.is_invalid(0.0));
        assert!(policy.is_invalid(f32::NAN));
        assert!(!policy.is_invalid(1.25));
    }
}
