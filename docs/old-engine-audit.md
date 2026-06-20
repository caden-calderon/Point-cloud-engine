# Old Engine Audit

Status: assessment sprint output, 2026-06-20.

This audit reviews the WebsiteV2 Point Engine and Kinect path as source material for `point-cloud-engine`. The goal is not to port the old implementation line-for-line. The goal is to preserve the contracts and visual discoveries that worked, then redesign the system around a Rust/WGPU-native live instrument.

## Evidence Reviewed

Point-cloud-engine planning docs:

- `/home/caden/projects/point-cloud-engine/AGENTS.md`
- `/home/caden/projects/point-cloud-engine/README.md`
- `/home/caden/projects/point-cloud-engine/docs/assessment-first.md`
- `/home/caden/projects/point-cloud-engine/docs/architecture-principles.md`
- `/home/caden/projects/point-cloud-engine/docs/repo-layout-proposal.md`
- `/home/caden/projects/point-cloud-engine/docs/website-integration.md`
- `/home/caden/projects/point-cloud-engine/docs/open-decisions.md`

WebsiteV2 docs and implementation:

- `/home/caden/projects/WebsiteV2/AGENTS.md`
- `/home/caden/projects/WebsiteV2/dev/active/phase-2-kinect-prep/context.md`
- `/home/caden/projects/WebsiteV2/dev/active/phase-2-kinect-prep/kinect-depth-pipeline-plan.md`
- `/home/caden/projects/WebsiteV2/dev/active/phase-2-kinect-prep/architecture.md`
- `/home/caden/projects/WebsiteV2/dev/active/project-staff-review/review.md`
- `/home/caden/projects/WebsiteV2/src/lib/demo/PointEngineDemo.svelte`
- `/home/caden/projects/WebsiteV2/src/lib/demo/PointEngineRuntimeView.svelte`
- `/home/caden/projects/WebsiteV2/src/lib/demo/liveKinectPreview.ts`
- `/home/caden/projects/WebsiteV2/src/lib/demo/sequenceLooks.ts`
- `/home/caden/projects/WebsiteV2/src/lib/engine/`
- `/home/caden/projects/WebsiteV2/src/lib/ui/Controls.svelte`
- `/home/caden/projects/WebsiteV2/src/lib/capture/types.ts`
- `/home/caden/projects/WebsiteV2/src/lib/server/captureControl.ts`
- `/home/caden/projects/WebsiteV2/src/routes/(main)/capture-control/+page.svelte`
- `/home/caden/projects/WebsiteV2/python/kinect_capture/`
- `/home/caden/projects/WebsiteV2/cpp/kinect_capture/kinect_capture_helper.cpp`
- `/home/caden/projects/WebsiteV2/tests/demo/`
- `/home/caden/projects/WebsiteV2/tests/engine/`
- `/home/caden/projects/WebsiteV2/tests/server/`

## Executive Findings

WebsiteV2 proved that the product direction is real. It has a working WebGL point renderer, tested typed-array frame contracts, RGBD and point-sequence playback, a metric Kinect unprojection path, a native libfreenect2 helper, live preview, raw/edited take handling, and meaningful tests.

The system also reached the limits of being a browser-first portfolio feature. Live Kinect preview is constrained by HTTP polling, JSON/base64 payloads, preview resolution, CPU sample generation, and Svelte component ownership. The next engine should move capture, frame contracts, graph execution, GPU resources, recording, and review into a native Rust/WGPU runtime. WebsiteV2 should consume exports, not own the live instrument.

The strongest old contracts to preserve are:

- `SampleSet.count` as an authoritative active-prefix contract.
- Typed, struct-of-arrays point attributes instead of object-per-point data.
- Metric depth semantics: `meters-camera-depth`.
- Depth camera intrinsics carried with metric depth.
- Stable source-pixel IDs for metric Kinect frames.
- Explicit coordinate metadata in manifests.
- Raw immutable takes plus edited metadata.
- Clear separation between fetch/asset policy and engine frame playback.

The biggest redesign needs are:

- Native frame transport and binary storage.
- GPU-first depth-to-point, matte, velocity, trails, and rendering.
- Operator/graph ownership instead of handwired demo orchestration.
- UI generated from parameter schemas instead of one giant control surface.
- A first-class recorder/review/export model.
- Performance targets and benchmark fixtures from day one.

## Current Old-System Map

WebsiteV2 currently contains four point/Kinect surfaces that must not be collapsed:

- Raw point-cloud playback: PLY/point-sequence manifests, good for truth/debug/stress testing.
- Stylized RGBD sampling: image/video/RGBD frames converted into painterly sampled points.
- Metric Kinect sequence playback: registered color plus meter depth and intrinsics converted into stable XYZ samples.
- Live Kinect preview: `/api/capture-control/preview` polling feeds metric samples directly into `GLPointRenderer`.

The core browser runtime uses:

- `SampleSet` typed arrays for positions, colors, radii, opacities, optional IDs, normals, velocities, anchors, barycentrics, and UVs.
- `FrameSequence` as a shared mutable playback buffer that copies only when visible frame index changes.
- `FrameSequenceLoader` to validate manifests while leaving URL/fetch policy to the app layer.
- `RasterAdapter`, `PlyAdapter`, `ImageAdapter`, and `MetricRgbdPointAdapter` as source-to-sample converters.
- `GLPointRenderer` as a Three.js `THREE.Points` shader renderer.

The old capture path uses:

- `cpp/kinect_capture/kinect_capture_helper.cpp` for libfreenect2 device access, registration, live capture, preview, factory calibration, and raw JSON frame output.
- `python/kinect_capture/capture.py` as the CLI command surface.
- `python/kinect_capture/control.py` for capture-control state, preview worker lifecycle, background recording, take metadata, and frame access.
- `python/kinect_capture/process.py` for raw bundle to RGBD export, including normalized and metric depth modes.
- SvelteKit API routes as a thin bridge from the browser to Python commands.
- `/capture-control` as the operator workflow for preview, record, stop, review, keep/discard, rename, and trim.

## What Works

### Engine Contracts

`SampleSet` is a good primitive. It is compact, predictable, renderer-friendly, and correctly documents that capacity and active count are separate. Tests cover this distinction in both playback and rendering.

`FrameSequence` is also a good browser-era playback primitive. It avoids reallocating playback buffers on every frame, copies only when the visible frame changes, supports clips, and has tests for loop/once/ping-pong behavior.

`FrameSequenceLoader` keeps asset routing outside the engine. That boundary should survive in the new repo as "IO loads bytes/frames; core validates and consumes typed contracts."

### Metric Kinect Contract

`MetricRgbdPointAdapter` is the important conceptual pivot. It takes registered RGB, float32 meter depth, depth dimensions, and intrinsics, then unprojects with:

```text
cameraX = ((pixelX + 0.5 - cx) / fx) * depthMeters
cameraY = ((pixelY + 0.5 - cy) / fy) * depthMeters
sceneX = cameraX
sceneY = -cameraY
sceneZ = -depthMeters
```

It also keeps stable row-major pixel IDs. This is exactly the behavior needed for motion history, velocity, masks, and trails.

### Capture and Review Workflow

The capture-control product model is strong:

- immutable raw takes
- edited metadata files
- status/progress state
- latest preview frame
- record/stop
- take list
- frame review
- rename
- keep/discard decision
- trim metadata

This is the right workflow vocabulary for the native tool. The implementation should change, not the product model.

### Calibration Trail

The C++ helper persists the important device information:

- libfreenect2 registration provenance
- depth camera intrinsics
- depth distortion coefficients
- color camera parameters
- registered color aligned to the depth grid
- meter depth in the same raster
- preview intrinsics scaled to the preview raster

The new engine should treat this as required capture provenance, not incidental metadata.

### Tests Worth Respecting

The old tests cover real contracts:

- metric unprojection, invalid-depth rejection, near/far meter clipping, and stable IDs
- live preview color/depth decoding and intrinsics requirements
- manifest validation and source policy separation
- `FrameSequence` playback and shared-buffer behavior
- renderer draw-range and active-prefix behavior
- capture export and raw/edited take workflows
- metric export without per-frame depth normalization
- hybrid external-camera metadata preservation

These should seed Rust golden tests and fixture-based integration tests.

### Visual Discoveries

`Spectral Veil` is a useful look direction: cyan-white, low saturation, additive glow, bloom, shimmer, subtle flow, and depth/crop staging. The exact WebGL uniforms should not become the engine architecture, but the look should become a preset/graph fixture in the new app.

The old path also proved an important failure mode: valid metric Kinect data can look broken if renderer radius and live defaults use mismatched semantics. The previous sub-pixel "dust" bug came from treating radius like a physical meter-space size while `GLPointRenderer` interpreted it as a point-size multiplier. The new engine must make point footprint units explicit.

## What Does Not Scale

### Browser-Owned Live Kinect

The live path is useful as a prototype, but it should not become the architecture:

- browser polls every roughly 120 ms
- payloads are JSON/base64
- frames are preview-resolution
- depth/color are decoded on the main/app side
- metric samples are rebuilt on CPU
- renderer buffers are replaced from Svelte state
- capture APIs are local dev routes inside a public portfolio repo

The native engine should own capture, transport, ring buffers, GPU upload, and scheduling directly.

### Large Mixed-Responsibility Files

The old code has several files that are mechanically functional but conceptually overloaded:

- `PointEngineDemo.svelte` is about 1,600 lines and owns modes, settings, asset discovery, image/RGBD/sequence loading, workers, live Kinect polling, debug API, renderer wiring, presets, and status strings.
- `Controls.svelte` is about 1,000 lines and binds UI directly to engine/demo implementation details.
- `/capture-control/+page.svelte` owns polling, mutation calls, canvas drawing, base64 decoding, state, playback, and layout.
- `python/kinect_capture/control.py` is over 1,100 lines and owns storage, state, preview workers, recording loops, review actions, process management, and status reconciliation.
- `kinect_capture_helper.cpp` hand-builds JSON while also owning device capture and registration.

This is survivable in a prototype. It will slow down every future operator, recorder, graph, and UI feature if copied.

### CPU-First Frame Preparation

The old system eagerly prepares full RGBD sequences into CPU `SampleSet[]` frames. It workerizes expensive prep, which helps the browser, but the model still creates large CPU arrays and then copies them into WebGL buffers.

For live Kinect, the expensive parts should move to persistent GPU resources:

- depth texture upload
- color texture upload
- validity/matte mask
- depth-to-XYZ
- stable decimation mask
- normals
- velocity
- trails/history
- color grading
- rendering

CPU point reconstruction should be a fixture/debug/export path, not the steady-state live path.

### JSON/Base64 as Runtime Transport

JSON/base64 is readable and test-friendly, but it is too expensive for high-throughput local live work. It inflates payload size, forces encode/decode work, and hides binary layout decisions.

Keep JSON manifests for reviewable metadata. Use binary chunks, mapped files, or direct in-memory buffers for runtime frame data.

### WebGL/Three Renderer Limits

`GLPointRenderer` was the right first renderer, but the new app needs more:

- compute-driven point generation
- GPU-resident frame histories
- splats/elliptical footprints
- post-process passes
- GPU timing
- explicit resource reuse
- better control over buffer layouts and staging

The old renderer also does CPU bounding-sphere updates and marks `material.needsUpdate = true` on every uniform update. Those are acceptable prototype costs but useful warnings for slider-heavy native interaction.

### Conflated Look and Geometry Settings

The old RGBD path has both normalized painterly depth and metric Kinect geometry. It now separates them better, but UI and presets can still cross semantic boundaries. `Spectral Veil` had normalized RGBD depth/crop defaults that should not automatically apply to live meter-space Kinect.

The new engine should distinguish:

- geometry truth
- sampling/decimation policy
- validity/matte policy
- render footprint
- color grade
- temporal behavior
- presentation camera

### No Real Operator Model

WebsiteV2 has adapters, processors, presets, and controls, but no first-class graph. Effects are hardwired through app state and shader uniforms. This makes creative iteration fast at first and brittle later.

The new repo should define operators as dataflow units with typed ports and parameter schemas, while keeping the first UI simple enough to feel like a stack.

## Mixed Responsibilities To Avoid Copying

Do not copy these old ownership patterns:

- Svelte component as engine session controller.
- UI controls as storage for engine parameter semantics.
- Look preset as a mix of geometry mode, sampler choice, clip filters, render params, and bloom params without a typed schema boundary.
- Export scripts as the only schema authority.
- Python process state as the capture engine.
- Browser API routes as live device transport.
- Renderer as both effect pipeline and resource scheduler.
- `SampleSet.radii` as a loosely named field with source-dependent units.

## Performance Bottlenecks

Primary bottlenecks observed or implied:

- JSON/base64 encode/decode for color and depth frames.
- HTTP polling and SvelteKit route overhead for live preview.
- CPU unprojection and point construction per live frame.
- Eager full-sequence preparation for RGBD playback.
- Weighted Voronoi sampling on large clips, even with workers.
- Repeated typed-array copies from prepared frames to playback buffers to renderer attributes.
- CPU bounding-sphere recomputation on every renderer sample upload.
- WebGL buffer replacement/reupload when capacities change.
- Fragment overdraw from large additive point sprites.
- Main-thread control/state churn for live slider and mode changes.

The new engine should benchmark these as explicit frame-path costs instead of guessing.

## Features Worth Preserving

Preserve as first-class concepts:

- `SampleSet.count` active-prefix semantics.
- Struct-of-arrays point layout.
- Stable point IDs.
- Metric depth semantics and intrinsics validation.
- Explicit coordinate spaces and axis conversions.
- Raw immutable capture plus edited metadata.
- Clip definitions with frame bounds and playback modes.
- Deterministic mock/sample data for no-hardware tests.
- Worker/background execution as a concept, translated into native threads/tasks.
- Look presets as named, serializable parameter sets.
- Live operator feedback with direct sliders.
- Depth clip controls in meters.
- Background/empty-room matte direction.
- Actual-motion trails from stable IDs.
- Website export as an artifact boundary.

## Features To Redesign

Redesign before implementation:

- Replace browser live transport with native frame sources and ring buffers.
- Replace JSON/base64 runtime frames with binary chunks or direct buffers.
- Replace CPU-first live reconstruction with GPU compute.
- Replace monolithic Svelte session state with engine session/app state models.
- Replace hardwired shader effects with operators.
- Replace renderer-specific point radius semantics with explicit footprint units.
- Replace normalized and metric RGBD ambiguity with typed frame families.
- Replace Python control monolith with native capture/record/review modules.
- Replace app-layer-only manifest schemas with versioned Rust-owned schema types.
- Replace "one renderer owns all effects" with geometry, temporal, color, render, and post-process stages.

## Tests And Contracts To Port

Port these old tests into Rust or fixture-level validation:

- Metric depth unprojection from pixel + intrinsics to camera/world coordinates.
- Invalid depth handling: zero, NaN, negative, sentinel invalid values.
- Near/far clipping in meters.
- Center crop and matte mask behavior.
- Stable pixel IDs across frames and decimation policies.
- Axis conversion between Kinect camera space and engine world.
- Frame manifest validation: fps, frame count, timestamps, clips, coordinate metadata.
- Raw capture bundle validation with calibration metadata.
- Metric export preserving meter depth without normalization.
- RGBD compatibility export for WebsiteV2.
- Raw/edited take immutability.
- Playback clip behavior and active-prefix count semantics.
- Renderer draw count independent of buffer capacity.
- No-hardware generated capture fixtures.
- Performance smoke fixtures for point counts, upload time, compute time, and render time.

## Audit Conclusion

WebsiteV2 should be treated as a successful prototype and future export consumer. It should not be the live architecture.

The new engine should start with a small Rust/WGPU workspace, versioned frame contracts, deterministic no-hardware fixtures, a native viewport, and one metric depth-to-point path. Then it should grow into static operators, live Kinect capture, matte/trails, recording/review, and WebsiteV2 export.

The next sprint may implement code only after the architecture proposal and roadmap in this repo are accepted.
