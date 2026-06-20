use std::env;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use point_core::{
    ClipRange, FixtureConfig, GeneratedFixtureSource, PointCloudFrame, UnprojectionOptions,
    rgbd_to_point_cloud,
};
use point_gpu::{ColorMode, RenderControls, SurfaceRenderer, render_points_to_png};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, KeyCode, NamedKey, PhysicalKey};
use winit::window::{Window, WindowId};

const DEFAULT_SCREENSHOT_WIDTH: u32 = 1280;
const DEFAULT_SCREENSHOT_HEIGHT: u32 = 720;

fn main() -> Result<()> {
    let config = AppConfig::parse(env::args().skip(1))?;
    if config.help {
        print_usage();
        return Ok(());
    }

    let AppConfig {
        mode,
        width,
        height,
        frame_index,
        help: _,
    } = config;

    match mode {
        AppMode::Window => run_window(frame_index),
        AppMode::Screenshot { output_path } => {
            run_screenshot(width, height, frame_index, output_path)
        }
    }
}

#[derive(Debug)]
struct AppConfig {
    mode: AppMode,
    width: u32,
    height: u32,
    frame_index: u64,
    help: bool,
}

#[derive(Debug)]
enum AppMode {
    Window,
    Screenshot { output_path: PathBuf },
}

impl AppConfig {
    fn parse(args: impl IntoIterator<Item = String>) -> Result<Self> {
        let mut mode = AppMode::Window;
        let mut width = DEFAULT_SCREENSHOT_WIDTH;
        let mut height = DEFAULT_SCREENSHOT_HEIGHT;
        let mut frame_index = 0;
        let mut help = false;
        let mut args = args.into_iter();

        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--help" | "-h" => help = true,
                "--screenshot" => {
                    let value = args
                        .next()
                        .ok_or_else(|| anyhow!("--screenshot requires an output path"))?;
                    mode = AppMode::Screenshot {
                        output_path: PathBuf::from(value),
                    };
                }
                "--width" => {
                    width = parse_u32_arg("--width", args.next())?;
                }
                "--height" => {
                    height = parse_u32_arg("--height", args.next())?;
                }
                "--frame" => {
                    frame_index = parse_u64_arg("--frame", args.next())?;
                }
                unknown => bail!("unknown argument: {unknown}"),
            }
        }

        Ok(Self {
            mode,
            width: width.max(1),
            height: height.max(1),
            frame_index,
            help,
        })
    }
}

fn parse_u32_arg(name: &'static str, value: Option<String>) -> Result<u32> {
    value
        .ok_or_else(|| anyhow!("{name} requires a value"))?
        .parse::<u32>()
        .with_context(|| format!("{name} must be an unsigned integer"))
}

fn parse_u64_arg(name: &'static str, value: Option<String>) -> Result<u64> {
    value
        .ok_or_else(|| anyhow!("{name} requires a value"))?
        .parse::<u64>()
        .with_context(|| format!("{name} must be an unsigned integer"))
}

fn print_usage() {
    println!(
        "Point Cloud Engine prototype\n\
         \n\
         Usage:\n\
           cargo run -p point-app\n\
           cargo run -p point-app -- --screenshot target/pce-smoke.png --frame 12\n\
         \n\
         Window controls:\n\
           Space pause/play, Left/Right frame, Up/Down point size\n\
           1 source color, 2 depth color, 3 pixel-id color\n\
           Z/X near clip down/up, C/V far clip down/up, R reset, Esc quit"
    );
}

fn run_screenshot(width: u32, height: u32, frame_index: u64, output_path: PathBuf) -> Result<()> {
    let mut engine = EngineState::new(frame_index)?;
    engine.rebuild_points()?;

    let stats = pollster::block_on(render_points_to_png(
        &engine.points,
        engine.controls,
        width,
        height,
        &output_path,
    ))?;

    println!(
        "wrote {} ({}x{}, {} points, {} nonblack pixels)",
        output_path.display(),
        stats.width,
        stats.height,
        stats.render_stats.point_count,
        stats.nonblack_pixels
    );

    Ok(())
}

fn run_window(frame_index: u64) -> Result<()> {
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = PointApp::new(frame_index)?;
    event_loop.run_app(&mut app)?;

    Ok(())
}

struct PointApp {
    engine: EngineState,
    window: Option<Arc<Window>>,
    renderer: Option<SurfaceRenderer>,
    last_title_update: Instant,
    fps_window_start: Instant,
    fps_frame_count: u32,
    fps: f32,
}

impl PointApp {
    fn new(frame_index: u64) -> Result<Self> {
        Ok(Self {
            engine: EngineState::new(frame_index)?,
            window: None,
            renderer: None,
            last_title_update: Instant::now(),
            fps_window_start: Instant::now(),
            fps_frame_count: 0,
            fps: 0.0,
        })
    }

    fn handle_key(&mut self, event_loop: &ActiveEventLoop, key: &KeyEvent) -> Result<()> {
        if key.state != ElementState::Pressed || key.repeat {
            return Ok(());
        }

        match (&key.logical_key, &key.physical_key) {
            (Key::Named(NamedKey::Escape), _) => event_loop.exit(),
            (Key::Named(NamedKey::Space), _) => {
                self.engine.auto_advance = !self.engine.auto_advance
            }
            (_, PhysicalKey::Code(KeyCode::ArrowRight)) => self.engine.step_frame(1)?,
            (_, PhysicalKey::Code(KeyCode::ArrowLeft)) => self.engine.step_frame(-1)?,
            (_, PhysicalKey::Code(KeyCode::ArrowUp)) => self.engine.adjust_point_size(1.0),
            (_, PhysicalKey::Code(KeyCode::ArrowDown)) => self.engine.adjust_point_size(-1.0),
            (_, PhysicalKey::Code(KeyCode::Digit1)) => {
                self.engine.controls.color_mode = ColorMode::Source
            }
            (_, PhysicalKey::Code(KeyCode::Digit2)) => {
                self.engine.controls.color_mode = ColorMode::Depth
            }
            (_, PhysicalKey::Code(KeyCode::Digit3)) => {
                self.engine.controls.color_mode = ColorMode::PixelId
            }
            (_, PhysicalKey::Code(KeyCode::KeyZ)) => self.engine.adjust_near_clip(-0.05)?,
            (_, PhysicalKey::Code(KeyCode::KeyX)) => self.engine.adjust_near_clip(0.05)?,
            (_, PhysicalKey::Code(KeyCode::KeyC)) => self.engine.adjust_far_clip(-0.05)?,
            (_, PhysicalKey::Code(KeyCode::KeyV)) => self.engine.adjust_far_clip(0.05)?,
            (_, PhysicalKey::Code(KeyCode::KeyR)) => self.engine.reset_controls()?,
            _ => {}
        }

        Ok(())
    }

    fn redraw(&mut self, event_loop: &ActiveEventLoop) {
        let Some(window) = &self.window else {
            return;
        };
        let Some(renderer) = &mut self.renderer else {
            return;
        };

        if let Err(error) = self.engine.maybe_advance() {
            eprintln!("point-app frame update failed: {error:#}");
            event_loop.exit();
            return;
        }

        if self.engine.points_dirty {
            renderer.upload_points(&self.engine.points);
            self.engine.points_dirty = false;
        }
        renderer.update_controls(self.engine.controls);

        window.pre_present_notify();
        match renderer.render() {
            Ok(()) => {
                self.record_frame();
                self.maybe_update_title();
            }
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                renderer.resize(renderer.size(), self.engine.controls);
            }
            Err(wgpu::SurfaceError::OutOfMemory) => {
                eprintln!("point-app WGPU surface is out of memory");
                event_loop.exit();
            }
            Err(wgpu::SurfaceError::Timeout) => {
                eprintln!("point-app WGPU surface timeout");
            }
            Err(wgpu::SurfaceError::Other) => {
                eprintln!("point-app WGPU surface error");
            }
        }
    }

    fn record_frame(&mut self) {
        self.fps_frame_count += 1;
        let elapsed = self.fps_window_start.elapsed();
        if elapsed >= Duration::from_secs(1) {
            self.fps = self.fps_frame_count as f32 / elapsed.as_secs_f32();
            self.fps_frame_count = 0;
            self.fps_window_start = Instant::now();
        }
    }

    fn maybe_update_title(&mut self) {
        if self.last_title_update.elapsed() < Duration::from_millis(150) {
            return;
        }
        self.last_title_update = Instant::now();

        if let Some(window) = &self.window {
            window.set_title(&self.engine.title(self.fps));
        }
    }
}

impl ApplicationHandler for PointApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        if let Err(error) = self.engine.rebuild_points() {
            eprintln!("point-app startup failed: {error:#}");
            event_loop.exit();
            return;
        }

        let attributes = Window::default_attributes()
            .with_title(self.engine.title(self.fps))
            .with_inner_size(PhysicalSize::new(1280, 720));
        let window = match event_loop.create_window(attributes) {
            Ok(window) => Arc::new(window),
            Err(error) => {
                eprintln!("point-app window creation failed: {error}");
                event_loop.exit();
                return;
            }
        };

        let renderer = match pollster::block_on(SurfaceRenderer::new(
            window.clone(),
            &self.engine.points,
            self.engine.controls,
        )) {
            Ok(renderer) => renderer,
            Err(error) => {
                eprintln!("point-app renderer startup failed: {error:#}");
                event_loop.exit();
                return;
            }
        };

        self.renderer = Some(renderer);
        self.window = Some(window);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(window) = &self.window else {
            return;
        };
        if window.id() != window_id {
            return;
        }

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(size, self.engine.controls);
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let Err(error) = self.handle_key(event_loop, &event) {
                    eprintln!("point-app input failed: {error:#}");
                    event_loop.exit();
                }
            }
            WindowEvent::RedrawRequested => self.redraw(event_loop),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}

struct EngineState {
    fixture: GeneratedFixtureSource,
    frame_index: u64,
    controls: RenderControls,
    points: PointCloudFrame,
    auto_advance: bool,
    points_dirty: bool,
    last_step: Instant,
}

impl EngineState {
    fn new(frame_index: u64) -> Result<Self> {
        let fixture = GeneratedFixtureSource::new(FixtureConfig::default())?;
        let rgbd = fixture.frame(frame_index)?;
        let points = rgbd_to_point_cloud(&rgbd, UnprojectionOptions::default())?;

        Ok(Self {
            fixture,
            frame_index,
            controls: RenderControls::default(),
            points,
            auto_advance: true,
            points_dirty: true,
            last_step: Instant::now(),
        })
    }

    fn rebuild_points(&mut self) -> Result<()> {
        let rgbd = self.fixture.frame(self.frame_index)?;
        let clip = ClipRange::new(self.controls.near_meters, self.controls.far_meters)?;
        self.points = rgbd_to_point_cloud(
            &rgbd,
            UnprojectionOptions {
                clip,
                target_space: point_core::CoordinateSpace::EngineWorld,
            },
        )?;
        self.points_dirty = true;
        Ok(())
    }

    fn maybe_advance(&mut self) -> Result<()> {
        if !self.auto_advance || self.last_step.elapsed() < Duration::from_millis(33) {
            return Ok(());
        }

        self.last_step = Instant::now();
        self.step_frame(1)
    }

    fn step_frame(&mut self, delta: i64) -> Result<()> {
        let frame_count = self.fixture.config().frame_count.max(1) as i64;
        self.frame_index = (self.frame_index as i64 + delta).rem_euclid(frame_count) as u64;
        self.rebuild_points()
    }

    fn adjust_point_size(&mut self, delta: f32) {
        self.controls.point_size_px = (self.controls.point_size_px + delta).clamp(1.0, 64.0);
    }

    fn adjust_near_clip(&mut self, delta: f32) -> Result<()> {
        self.controls.near_meters =
            (self.controls.near_meters + delta).clamp(0.05, self.controls.far_meters - 0.05);
        self.rebuild_points()
    }

    fn adjust_far_clip(&mut self, delta: f32) -> Result<()> {
        self.controls.far_meters =
            (self.controls.far_meters + delta).clamp(self.controls.near_meters + 0.05, 50.0);
        self.rebuild_points()
    }

    fn reset_controls(&mut self) -> Result<()> {
        self.controls = RenderControls::default();
        self.rebuild_points()
    }

    fn title(&self, fps: f32) -> String {
        let playback = if self.auto_advance { "play" } else { "pause" };
        format!(
            "Point Cloud Engine | frame {:03}/{:03} | {} pts | {:.0}px | {:.2}-{:.2}m | {} | {:.0} fps | {playback}",
            self.frame_index,
            self.fixture.config().frame_count.saturating_sub(1),
            self.points.count(),
            self.controls.point_size_px,
            self.controls.near_meters,
            self.controls.far_meters,
            self.controls.color_mode.label(),
            fps,
        )
    }
}
