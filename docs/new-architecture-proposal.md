# New Architecture Proposal

Status: assessment sprint output, 2026-06-20.

Point Cloud Engine should be a Rust/WGPU-native creative instrument for live Kinect/depth point-cloud work. WebsiteV2 remains a downstream presentation and playback surface. The new engine should learn from WebsiteV2, not inherit its browser-first constraints.

## Architecture Position

Build a native app with a reusable engine core:

```text
sources
  -> versioned frame contracts
  -> operator graph / stack
  -> scheduler
  -> CPU and GPU resources
  -> renderer / outputs
  -> recorder / export
  -> UI shell
```

The first production path should be narrow:

```text
generated/sample depth
  -> DepthFrame + ColorFrame
  -> GPU depth-to-points
  -> point renderer
  -> still/video/export fixture
```

Then add real Kinect and operator complexity after the contracts are proven.

## Recommended Crate Layout

Do not create every crate on day one. Start with a small workspace and split only when boundaries become real.

### Phase 1 Crates

```text
crates/
  point-core/
  point-gpu/
  point-app/
```

`point-core`

- Owns versioned data contracts.
- Owns coordinate spaces, camera intrinsics/extrinsics, timestamps, frame IDs, sample IDs, parameter schemas, and manifest types.
- Has no dependency on UI or WGPU.
- Provides deterministic fixture generation for tests if that does not grow too large.

`point-gpu`

- Owns WGPU device/resource abstractions, shader modules, compute pipelines, render pipelines, GPU frame resources, timing queries, and render outputs.
- Depends on `point-core`.
- Does not depend on app UI state.

`point-app`

- Owns window/event loop, native UI shell, app session state, command routing, and the first runnable prototype.
- Depends on `point-core` and `point-gpu`.

### Phase 2 Crates

Split these when the first renderer and fixtures are working:

```text
crates/
  point-graph/
  point-io/
  point-kinect/
  point-ui/
```

`point-graph`

- Operator descriptors.
- Typed ports.
- Static operator registry.
- Graph/stack serialization.
- Parameter update routing.
- Scheduling metadata.

`point-io`

- Raw capture bundles.
- Edited project/take metadata.
- Binary chunk readers/writers.
- WebsiteV2 export.
- Still/video export hooks.
- Schema migration helpers.

`point-kinect`

- Kinect device probing and capture.
- Calibration capture and validation.
- Registered color/depth source.
- Preview and recording frame source.
- Initial compatibility adapter for existing WebsiteV2 capture bundles.

`point-ui`

- UI-neutral panel/view-model concepts.
- Parameter control descriptors.
- Recorder/review state models.
- Preset browser state.
- No engine logic.

### Later Crates

```text
crates/
  point-bench/
  point-wasm/
  point-plugins/
```

`point-bench` can own repeatable benchmarks and sample workloads.

`point-wasm` is a later browser subset for playback/export consumption only. It must not force the native engine design.

`point-plugins` is optional and should wait until static operators prove which extension seams are real.

## Data And Frame Contracts

Every frame and resource must say what it is, where it came from, what coordinate space it uses, and what units it carries.

### Common Frame Header

Every CPU frame should carry:

- schema version
- source ID
- frame index
- timestamp in nanoseconds or milliseconds
- capture monotonic timestamp when available
- coordinate space
- units
- dimensions or point count
- format/encoding
- provenance metadata
- optional calibration reference ID

### Core Frame Types

`DepthFrame`

- Width, height.
- Format: start with `f32_meters`.
- Invalid value policy: explicit sentinel plus validity mask support.
- Semantics: `meters_camera_depth`.
- Coordinate space: `kinect_depth_camera_meters` or a named generated fixture space.
- Intrinsics reference or inline intrinsics.

`ColorFrame`

- Width, height.
- Format: start with `rgba8_srgb`.
- Registration target: e.g. `registered_to_depth_grid`.
- Color source: Kinect color, external camera remap, generated fixture, file.

`RgbdFrame`

- Color frame plus depth frame with matching raster grid.
- Registration metadata must make the shared grid explicit.
- May reference frames instead of copying them.

`PointCloudFrame`

- CPU debug/export representation.
- Struct-of-arrays layout.
- Required: positions, colors or color source, count.
- Optional: IDs, radii/footprints, opacity, normals, velocity, UV, mask, confidence.
- Should keep the old active-prefix principle: capacity and active count are separate.

`GpuFrameResources`

- Depth texture.
- Color texture.
- Validity/matte texture.
- Point position buffer.
- Point attribute buffer.
- Optional normal/velocity/history buffers.
- Resource state and capacity.
- Timestamp/frame identity for synchronization.

### Coordinate Spaces

Use explicit names and test every conversion:

- `kinect_depth_camera_meters`: depth camera space, meters, positive Z away from the sensor.
- `engine_world`: native app world space after axis conversion and user transform.
- `view_space`: camera-relative view.
- `clip_space`: post-projection.

The old renderer conversion should become a named transform:

```text
engine_world.x = camera.x
engine_world.y = -camera.y
engine_world.z = -camera.z
```

Do not hide axis flips inside UI settings or shader constants without a matching contract and test.

### Parameters And Presets

Parameters should be schema-driven:

- ID
- label
- type: bool, enum, int, float, color, vec2, vec3, curve, file, trigger
- range and step where relevant
- default
- units
- automation/modulation support
- realtime safety
- persistence behavior

Presets should store graph/operator parameter values, not arbitrary UI component state.

## Kinect And Live Input Architecture

The new engine should make live Kinect local desktop functionality.

### Source Abstraction

Define a frame-source boundary around:

- `probe`
- `open`
- `start`
- `next_frame` or callback delivery
- `stop`
- `calibration`
- `status`
- `errors`

Initial sources:

- Generated fixture source.
- File/capture-bundle source for old WebsiteV2 exports.
- Kinect v2 source.

### Kinect v2 Recommendation

Prefer a `point-kinect` crate that hides backend details behind the frame-source contract.

Near-term backend options:

1. Existing C++ helper as a compatibility/fixture bridge.
2. Dedicated C or C++ ABI bridge for libfreenect2.
3. Direct Rust binding only if it is maintained enough and does not slow down the first live prototype.

Recommendation: keep the old helper as a reference and temporary compatibility input, but design the new engine around a native backend trait plus a dedicated libfreenect2 bridge. Do not make Python, SvelteKit routes, or HTTP polling first-class live transport.

### Runtime Shape

The live path should look like:

```text
capture thread
  -> bounded frame ring
  -> scheduler picks latest/display frame
  -> WGPU upload ring
  -> compute/render graph
  -> UI stats and recorder
```

The recorder should be able to subscribe to raw frames without blocking the live viewport.

### Calibration

Persist calibration as required data:

- sensor model
- serial
- color/depth native resolutions
- depth intrinsics
- distortion coefficients
- color camera parameters
- registration provider and algorithm
- coordinate-space description
- generated/temporary fallback warnings when used

Legacy fallback intrinsics must be allowed only for imported old takes and visibly marked.

## GPU / WGPU Architecture

The GPU path is the main reason for the rewrite.

### Resource Model

Keep resources persistent:

- depth texture ring
- color texture ring
- validity/matte texture ring
- point buffers sized by capacity
- history buffers for previous positions/depth
- uniform/storage buffers for camera and parameters
- render targets for viewport and export

Avoid rebuilding CPU point arrays every frame once the first prototype is proven.

### Compute Stages

First compute stages:

1. Depth validity and clipping.
2. Depth-to-XYZ unprojection.
3. Stable decimation mask.
4. Color/attribute assignment.

Next compute stages:

1. Empty-room/background matte.
2. Normal estimation from metric depth.
3. Velocity from stable IDs or pixel positions.
4. Temporal trail/history construction.
5. Field/noise/attractor behavior.
6. LOD or density allocation.

### Render Stages

Start with point sprites:

- one position buffer
- one attribute buffer
- explicit footprint mode
- depth write/blend mode controlled by render operator params

Then add:

- elliptical splats
- additive/normal blend variants
- bloom/post processing
- accumulation trails
- still/video export targets

### Performance Instrumentation

Add timing from the beginning:

- capture frame age
- CPU decode/upload time
- GPU compute time
- render pass time
- point count
- dropped/skipped frames
- recorder write latency
- export throughput

The UI should expose these as an operator-grade performance panel.

## Plugin / Operator Graph Model

Use static operators first. Do not start with dynamic plugin loading.

### Operator Descriptor

Each operator declares:

- stable ID
- display name
- category
- version
- input ports
- output ports
- parameter schema
- execution domain: CPU, GPU compute, render, IO, source
- resource needs
- latency/realtime notes
- serialization support

### Port Types

Initial port families:

- `DepthFrame`
- `ColorFrame`
- `RgbdFrame`
- `PointCloudFrame`
- `GpuDepthTexture`
- `GpuColorTexture`
- `GpuPointBuffer`
- `MaskFrame`
- `VelocityFrame`
- `TrailFrame`
- `RenderTarget`
- `ClipManifest`

### Graph Strategy

Implement a minimal graph from day one, but present the first UI as a linear stack.

Why:

- A hardcoded pipeline will quickly recreate the old demo component problem.
- A full node editor too early will distract from the first renderer/capture path.
- A DAG-capable model with stack UI gives future room without overbuilding the first screen.

### First Static Operators

Source:

- generated depth fixture
- capture-bundle playback
- later: Kinect v2 live source

Geometry:

- depth-to-points
- transform
- crop/clip
- decimate

Mask:

- depth clip
- center crop
- empty-room matte

Temporal:

- previous-frame velocity
- temporal veil/trails

Color:

- source color
- monochrome/cyan grade
- gradient by depth/velocity

Render:

- point sprite renderer
- bloom/post process

Output:

- still capture
- raw clip recorder
- WebsiteV2 export

## UI Shell Strategy

Start with a native UI that is fast to build and hard to misinterpret.

Recommendation:

- `winit` plus `wgpu` viewport.
- `egui` for the first shell.
- Parameter panels generated from operator schemas.
- No Tauri/Svelte dependency in engine crates.

First shell panels:

- Source
- Viewport
- Graph/Stack
- Look
- Kinect/Calibration
- Recorder
- Review
- Export
- Performance
- Logs/Diagnostics

Later, if the tool needs a more custom creative UI, add Tauri/Svelte as an app shell that talks to the same core/session model. Do not move engine logic into the web UI.

## Recording And Export Strategy

Separate three recording/export concepts.

### Raw Capture

Raw sensor truth:

```text
pce-capture-v1/
  manifest.json
  calibration.json
  frames/
    depth-000000.bin
    color-000000.bin
```

The manifest records frame timing, formats, dimensions, source, calibration, coordinate spaces, and provenance.

### Project / Edited Take

Non-destructive creative metadata:

```text
pce-project-v1/
  project.json
  takes/
  graphs/
  presets/
  thumbnails/
```

This stores trims, keep/discard decisions, graph presets, camera views, export settings, notes, and review metadata without mutating raw capture.

### Rendered / Website Export

Public consumable artifacts:

```text
point-cloud-export-v1/
  manifest.json
  preview.mp4
  stills/
  clips/
  frames/
  thumbnails/
  presets/
```

Website exports can include:

- rendered video
- stills
- lightweight point clips
- RGBD clips compatible with existing WebsiteV2 import paths
- preset/look metadata
- camera defaults
- provenance notes

## WebsiteV2 Integration Contract

WebsiteV2 should not import native internals in the early architecture.

The first integration should be artifact-based:

- JSON manifest for reviewable metadata.
- Binary chunks for efficient point/RGBD data where WebsiteV2 can consume them.
- Optional compatibility export to the old JSON/base64 RGBD manifest for immediate WebsiteV2 playback.
- Rendered MP4/stills for portfolio pages.
- Preset/look metadata so WebsiteV2 can describe what was authored.

WebsiteV2 responsibilities:

- project pages
- public playback
- screenshots/video presentation
- lightweight interactive viewers
- writing/case study material

Native engine responsibilities:

- live Kinect capture
- calibration
- GPU operator graph
- live look authoring
- recording/review
- high-quality exports

## Initial Decisions From Assessment

- Use Rust/WGPU as the native architecture center.
- Keep WebsiteV2 as a consumer, not the live engine host.
- Keep JSON manifests for metadata, but use binary chunks or native buffers for runtime frame data.
- Keep metric depth and coordinate spaces explicit.
- Start with static operators and a registry.
- Implement a minimal graph model early, with stack-style UI first.
- Start with `egui` unless a future UI sprint explicitly chooses Tauri/Svelte.
- Preserve old capture/review workflow concepts.
- Preserve old tests as contract seeds.
- Delay dynamic plugins until static operators reveal real extension seams.

## Main Risks

- Overbuilding graph/plugin infrastructure before the first renderer proves the frame path.
- Underbuilding contracts and recreating the WebsiteV2 monolith.
- Letting old JSON/base64 compatibility dictate native performance.
- Treating Kinect v2 details as universal depth-camera truths.
- Hiding coordinate transforms in shaders or UI settings.
- Recording only final visuals and losing raw sensor truth.
- Building a beautiful UI before the frame/resource model is reliable.

## Stop Condition Before Implementation

Do not write production Rust until the first implementation milestone is explicit:

- crate set selected
- initial frame schemas written down
- sample fixture selected
- first WGPU render path scoped
- validation commands defined
- performance counters named
