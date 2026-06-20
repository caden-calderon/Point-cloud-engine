# Implementation Notes

Status: Milestone 1 foundation started, 2026-06-20.

## What Is Real Now

The repo now has a small Rust workspace:

```text
crates/
  point-core/
  point-gpu/
  point-app/
```

`point-core` owns the first portable contracts and CPU oracle path:

- `DepthFrame`, `ColorFrame`, `RgbdFrame`, and `PointCloudFrame`
- `CameraIntrinsics`, `FrameId`, `FrameTimestamp`, dimensions, coordinate spaces, depth semantics, color format, and invalid-depth policy
- metric depth unprojection from pixel centers:

```text
camera_x = ((pixel_x + 0.5 - cx) / fx) * depth_meters
camera_y = ((pixel_y + 0.5 - cy) / fy) * depth_meters
camera_z = depth_meters
```

- explicit Kinect/generated camera-space to engine-world conversion:

```text
engine_world.x = camera.x
engine_world.y = -camera.y
engine_world.z = -camera.z
```

- near/far clipping in meters
- stable row-major pixel IDs
- active point count separated from point buffer capacity
- deterministic generated RGBD fixture with registered color, meter depth, known intrinsics, and a moving silhouette-like shape

`point-gpu` owns the first WGPU rendering foundation:

- WGPU device/surface helpers
- GPU point instance buffer layout
- instanced quad point sprites instead of fixed one-pixel point primitives
- explicit screen-pixel point footprint via `RenderControls::point_size_px`
- source, depth, and pixel-ID color modes
- offscreen PNG rendering for repeatable no-window smoke verification

`point-app` owns the first runnable prototype:

- native `winit` window by default
- deterministic fixture playback
- keyboard controls for frame stepping, pause/play, point size, clip range, color mode, reset, and quit
- status in the window title with frame, point count, point size, clip range, color mode, and FPS
- `--screenshot` mode for repeatable rendered fixture output

## Commands

Run the native window:

```bash
cargo run -p point-app
```

Generate a deterministic smoke screenshot:

```bash
cargo run -p point-app -- --screenshot target/pce-smoke.png --frame 42 --width 1280 --height 720
```

Window controls:

```text
Space pause/play
Left/Right frame step
Up/Down point size
1 source color
2 depth color
3 pixel-ID color
Z/X near clip down/up
C/V far clip down/up
R reset
Esc quit
```

## Intentional Non-Goals In This Sprint

The app does not implement live Kinect capture yet. That stays deferred until the no-hardware contract/render path is reliable.

The app does not implement dynamic plugins. The operator direction remains static registry first.

The app does not yet implement GPU depth-to-point compute. CPU unprojection is the oracle and currently feeds the first renderer. The next GPU sprint should move depth/color upload and unprojection into persistent WGPU resources while keeping the CPU path as a test oracle.

The app does not yet implement recording, review, or WebsiteV2 export. Those should be added after the first GPU depth-to-point path so file formats do not encode a temporary CPU-only runtime shape.

## Next Technical Seams

### GPU Depth-To-Point Compute

Recommended next path:

1. Upload generated `DepthFrame` as an `R32Float` texture.
2. Upload registered `ColorFrame` as an `Rgba8UnormSrgb` texture.
3. Add a WGSL compute pass that writes a persistent point buffer.
4. Match CPU oracle behavior for invalid depth, near/far clipping, pixel-center intrinsics, axis conversion, and stable pixel IDs.
5. Add a tiny GPU readback test on a small fixture before trusting visual output.

### Live Kinect

Recommended next path:

1. Define a frame-source trait around generated/file/live sources.
2. Keep deterministic fixtures as the no-device fallback.
3. Add `point-kinect` only when capture code is ready to live behind that trait.
4. Preserve registered color, meter depth, intrinsics, calibration provenance, and frame timing as required metadata.

### Operator Graph

Recommended next path:

1. Add a minimal static operator descriptor model after GPU compute exists.
2. Start with a linear stack UI, not a node editor.
3. Serialize logical ports and parameter values, not raw GPU handles.
4. Keep point footprint units explicit in render operators.

### Recording And Export

Recommended next path:

1. Draft `docs/data-formats.md` before writing capture/export code.
2. Start with JSON manifests plus little-endian binary chunks.
3. Keep raw capture immutable and edited take metadata separate.
4. Make WebsiteV2 consume exported artifacts, not native internals.
