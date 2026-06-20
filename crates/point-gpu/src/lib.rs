//! WGPU rendering and GPU resource helpers for Point Cloud Engine.

pub mod offscreen;
pub mod point;
pub mod renderer;
pub mod surface;

pub use offscreen::{OffscreenRenderStats, render_points_to_png};
pub use point::GpuPoint;
pub use renderer::{ColorMode, PointRenderPipeline, RenderControls, RenderStats};
pub use surface::SurfaceRenderer;
