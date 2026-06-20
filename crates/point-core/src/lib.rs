//! Portable contracts and CPU reference math for Point Cloud Engine.

pub mod fixture;
pub mod frame;
pub mod geometry;
pub mod point;

pub use fixture::{FixtureConfig, GeneratedFixtureSource};
pub use frame::{
    CameraIntrinsics, ColorFormat, ColorFrame, ColorRegistration, CoordinateSpace, DepthFormat,
    DepthFrame, DepthInvalidPolicy, DepthSemantics, FrameDimensions, FrameHeader, FrameId,
    FrameTimestamp, RgbdFrame,
};
pub use geometry::{
    ClipRange, GeometryError, UnprojectionOptions, camera_to_engine_world, rgbd_to_point_cloud,
    stable_pixel_id, unproject_depth_pixel,
};
pub use point::{PointCloudFrame, StablePointId};
