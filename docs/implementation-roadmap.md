# Implementation Roadmap

Status: assessment sprint output, 2026-06-20.

This roadmap assumes the assessment docs are accepted before production Rust begins. Each milestone should leave behind passing tests, sample inputs, and enough documentation for a fresh agent to continue safely.

## Milestone 0 - Planning Closeout

Goal: make the repo a reliable launchpad for implementation.

Deliverables:

- `docs/old-engine-audit.md`
- `docs/new-architecture-proposal.md`
- `docs/implementation-roadmap.md`
- updated `docs/open-decisions.md`
- optional `docs/data-formats.md` in the first implementation sprint

Validation:

- Docs cite the old files reviewed.
- No production Rust engine code added.
- Open decisions are narrowed into recommended next calls.

Exit criteria:

- Caden approves the architecture direction or asks for revisions.
- First implementation milestone is selected.

## Milestone 1 - No-Hardware Native Prototype

Goal: prove the native app, frame contracts, fixtures, and first WGPU point renderer without Kinect hardware.

Recommended scope:

- Create Cargo workspace with:
  - `point-core`
  - `point-gpu`
  - `point-app`
- Define initial frame contracts:
  - `DepthFrame`
  - `ColorFrame`
  - `RgbdFrame`
  - `PointCloudFrame`
  - camera intrinsics
  - coordinate spaces
  - frame timestamps
- Add deterministic fixture source:
  - moving depth silhouette
  - color registered to depth grid
  - known intrinsics
- Build a native WGPU viewport.
- Render points from generated fixture data.
- Add a minimal UI panel for point count, depth clip, point size, and color mode.

Keep it intentionally narrow:

- No dynamic plugins.
- No live Kinect.
- No WebsiteV2 importer changes.
- No complex graph UI.

Validation:

- `cargo fmt`
- `cargo test`
- `cargo clippy`
- golden tests for depth unprojection and axis conversion
- test invalid depth handling
- test active count/capacity if CPU point frames exist
- run the native app and capture a screenshot
- record first benchmark numbers:
  - generated frame rate
  - point count
  - CPU frame generation time
  - WGPU upload time
  - render pass time

Exit criteria:

- Native window displays a nonblank moving point cloud from deterministic generated depth.
- Coordinate-space tests prove the old metric adapter contract in Rust.
- Performance stats are visible or logged.

## Milestone 2 - GPU-First Depth-To-Point Path

Goal: move the important geometry path onto the GPU before live hardware arrives.

Recommended scope:

- Upload generated `DepthFrame` and `ColorFrame` as textures.
- Add WGSL compute for:
  - depth validity
  - near/far clipping
  - metric unprojection
  - stable pixel ID or index mapping
  - point attribute buffer output
- Add persistent GPU buffers sized by capacity.
- Add GPU timing hooks.
- Keep CPU unprojection as a test oracle/debug path.

Validation:

- CPU and GPU unprojection agree on a small fixture.
- Invalid depth, clipping, and axis conversion match golden tests.
- Repeated frames reuse GPU allocations.
- Benchmarks compare CPU unprojection vs GPU compute.
- App remains interactive while changing parameters.

Exit criteria:

- Generated depth renders through GPU-computed point buffers.
- No full CPU point reconstruction is required for the live-style path.

## Milestone 3 - First Live Kinect Prototype

Goal: connect Kinect v2 frames to the native app without going through WebsiteV2, SvelteKit routes, or browser polling.

Recommended scope:

- Add `point-kinect` crate or temporary module behind a frame-source trait.
- Support Kinect v2/libfreenect2 first.
- Use one of:
  - dedicated C/C++ ABI bridge to libfreenect2
  - existing helper as a temporary process backend
- Capture registered color and meter depth aligned to the depth grid.
- Persist calibration metadata.
- Feed live frames into the WGPU upload ring.
- Show provider status, frame age, dropped frames, and errors in UI.

Validation:

- `cargo fmt`
- `cargo test`
- `cargo clippy`
- no-hardware tests still pass with fixture source
- live probe reports device availability and serial when USB is visible
- one live preview session reaches target frame cadence
- captured frame has:
  - color dimensions
  - depth dimensions
  - meter depth semantics
  - intrinsics
  - calibration provenance
- capture-to-display latency measured

Exit criteria:

- Native app displays live Kinect point cloud.
- App can fall back to deterministic fixtures when no hardware is visible.
- Live source is isolated behind the same source contract as fixtures/files.

## Milestone 4 - First Operator / Effects Sprint

Goal: introduce the operator model without building a full node editor.

Recommended scope:

- Add `point-graph`.
- Implement static operator registry.
- Represent first graph as a serializable stack.
- Add parameter schemas and UI-generated controls.
- Operators:
  - source fixture/live
  - depth clip
  - center crop
  - depth-to-points
  - transform
  - source color/cyan grade
  - point renderer
  - bloom/post process if ready

Then add first Kinect-specific effects:

- empty-room depth matte
- velocity from stable IDs/pixels
- temporal veil/trail
- shimmer/flow as optional accent, not primary motion truth

Validation:

- graph serialization round-trips
- parameter schema tests
- operator port compatibility tests
- matte tests from fixture pairs
- velocity tests from two deterministic frames
- app UI updates operator params without restarting graph
- benchmark each operator stage

Exit criteria:

- A saved stack can recreate a look.
- Motion trails follow actual frame-to-frame movement in fixtures.
- Kinect look-dev is no longer just shader noise.

## Milestone 5 - Recording And Review

Goal: bring the strong WebsiteV2 capture-control workflow into the native app.

Recommended scope:

- Add `point-io`.
- Define `pce-capture-v1`:
  - manifest
  - calibration
  - binary color/depth chunks
  - frame timing
- Define edited take metadata:
  - label
  - decision
  - trim
  - notes
  - graph/preset snapshot
- Add recorder that can write raw frames without blocking the viewport.
- Add review UI:
  - take list
  - frame scrub
  - color/depth preview
  - keep/discard
  - rename
  - trim
- Keep raw capture immutable.

Validation:

- record no-hardware fixture take
- record live Kinect take if hardware visible
- reload take and scrub frames
- edit metadata without changing raw chunks
- corrupt/missing-frame error tests
- write throughput benchmark
- capture under load while viewport remains responsive

Exit criteria:

- The native app can record, review, trim, and preserve raw captures.
- Old WebsiteV2 workflow concepts exist without Python/Svelte ownership.

## Milestone 6 - First WebsiteV2 Export Sprint

Goal: export native engine output into artifacts WebsiteV2 can consume without native runtime coupling.

Recommended scope:

- Define `point-cloud-export-v1`.
- Export:
  - manifest
  - preview still
  - preview video if video encoding path is ready
  - lightweight point clip or RGBD clip
  - preset/look metadata
  - camera defaults
  - provenance notes
- Add compatibility export for WebsiteV2's existing RGBD manifest where practical:
  - `manifest.json`
  - `color-0000.json`
  - `depth-0000.json`
  - `meters-camera-depth` option
- Add validation tool to inspect exports.

Validation:

- export from generated fixture
- export from recorded Kinect take if available
- validate manifest and frame counts
- compare depth units and intrinsics
- load compatibility export in WebsiteV2 manually or with a small smoke when requested
- ensure WebsiteV2 does not import native internals

Exit criteria:

- A native-authored point-cloud artifact appears in WebsiteV2 through exported files.
- WebsiteV2 remains a consumer/presenter.

## Milestone 7 - Performance And Polish Pass

Goal: make the first usable instrument feel trustworthy.

Recommended scope:

- Benchmark real frame paths.
- Add performance HUD.
- Stabilize memory allocations.
- Add GPU timestamp queries where supported.
- Tune default presets.
- Add app-level error handling and logs.
- Add sample project/take fixtures.
- Document hardware setup.

Suggested performance targets to validate or revise:

- generated fixture: 60 fps at 200k points on Caden's local GPU
- live Kinect v2 ingest: target 30 fps source cadence when possible
- live render: interactive at 100k-250k rendered points
- capture-to-display latency: measure first, then target under 50 ms for preview mode
- recorder: no viewport stalls during raw capture
- export: deterministic, resumable, and validated

Exit criteria:

- The tool is stable enough for a real look-dev session.
- Known bottlenecks are measured rather than guessed.

## Cross-Milestone Validation Rules

Always keep deterministic no-hardware fixtures working. Hardware-dependent work must have a fixture-backed test path.

For Rust milestones:

- run `cargo fmt`
- run `cargo test`
- run `cargo clippy`
- add focused tests with each data/math/operator change

For GPU milestones:

- keep CPU oracle tests for small inputs
- inspect a rendered screenshot or app window before calling visual work done
- record timing numbers
- verify nonblank output

For capture milestones:

- validate metadata and calibration
- test no-device fallback
- test corrupted/missing frame failure paths
- keep raw and edited metadata separate

For WebsiteV2 export:

- validate schema
- test at least one exported artifact
- keep compatibility exports explicitly versioned

## First Sprint Recommendation

After these docs are approved, the first implementation sprint should be Milestone 1 plus the smallest useful part of Milestone 2:

1. Cargo workspace.
2. Core frame/contracts.
3. Generated depth fixture.
4. WGPU point viewport.
5. CPU oracle tests for metric unprojection.
6. One visible no-hardware point cloud.

That path proves the native foundation before the work gets tangled with Kinect drivers, file formats, or graph UI.
