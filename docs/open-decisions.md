# Open Decisions

Status: narrowed by the old-engine assessment on 2026-06-20.

This file now separates decisions made during assessment from questions that still need a final call before or during implementation.

## Decisions Made

### First Runnable Prototype

Decision: Milestone 1 starts with CPU-generated point buffers feeding an instanced-quad WGPU point renderer.

Reasoning: CPU unprojection is the oracle for the old metric Kinect contract. Rendering CPU-generated points first proves contracts, fixture determinism, point footprint units, and the native app loop before GPU compute becomes another variable.

Status: implemented in `point-core`, `point-gpu`, and `point-app` on 2026-06-20.

### Point Footprint Units

Decision: the first renderer exposes point footprint in screen pixels as `point_size_px`.

Reasoning: WebsiteV2's live preview bug showed that loosely named radius fields can make valid metric points appear as dust. The native renderer should not imply that render footprint is a meter-space physical size.

Status: implemented in the WGPU instanced-quad renderer.

### WebsiteV2 Relationship

Decision: WebsiteV2 is a downstream presentation/playback/export consumer, not the live engine host.

Reasoning: the old live path is useful but constrained by browser polling, JSON/base64, preview resolution, WebGL, and Svelte-owned orchestration. The native app should own capture, GPU effects, recording, review, and export.

### Engine Center

Decision: Rust/WGPU is the architecture center.

Reasoning: the future system needs persistent GPU resources, compute passes, native capture, typed contracts, and performance instrumentation that the old browser stack cannot own cleanly.

### First Implementation Shape

Decision: start small with `point-core`, `point-gpu`, and `point-app`.

Reasoning: the proposed full workspace is useful directionally, but creating every crate before the first renderer would be ceremony. Split `point-graph`, `point-kinect`, `point-io`, and `point-ui` when their boundaries become real.

### Frame Contracts

Decision: keep metric depth and coordinate spaces explicit from day one.

Reasoning: the old system's strongest contract is `meters-camera-depth` plus intrinsics and stable pixel IDs. The new engine should preserve that and test axis conversion directly.

### Runtime Format Direction

Decision: use JSON manifests for metadata, but do not use JSON/base64 as the native runtime frame transport.

Reasoning: JSON/base64 is useful for WebsiteV2 compatibility and human inspection, but it is too expensive for high-throughput live desktop work.

### Operator Model

Decision: static operator registry first.

Reasoning: Rust dynamic plugin ABI work is premature. Static operators plus serialized graph/parameter schemas will reveal the actual extension seams.

### Graph Shape

Decision: implement a minimal graph-capable model early, but present the first UI as a linear stack.

Reasoning: a hardcoded pipeline risks recreating `PointEngineDemo.svelte`; a full node editor too early would distract from capture/render correctness.

### UI Shell

Decision: prefer native `egui` for the first tool shell.

Reasoning: fast iteration, direct WGPU viewport integration, and schema-driven controls matter more than custom UI polish in the first implementation sprint. Tauri/Svelte can be revisited later as a shell, not an engine dependency.

### Workflow Concepts

Decision: preserve WebsiteV2's raw/edited take workflow.

Reasoning: immutable raw capture plus edited metadata is the right model for record/review/trim/keep/discard.

## Still Open

### Kinect Runtime

Question: should the first live backend use a dedicated C/C++ ABI bridge, the existing helper as a process backend, or a direct Rust binding?

Recommendation: design `point-kinect` around a backend trait. Use deterministic fixture and old capture-bundle playback first. For live Kinect v2, prefer a dedicated libfreenect2 bridge; keep the old helper as a temporary compatibility/reference path if it accelerates the first live prototype.

Still needed:

- confirm Kinect v2 is the first supported model
- decide whether Azure Kinect or other depth cameras are near-term
- decide whether helper process overhead is acceptable for the first live smoke

### Binary Format

Question: what is the exact binary chunk layout for `pce-capture-v1` and `point-cloud-export-v1`?

Recommendation: start with simple manifest JSON plus little-endian binary chunks. Delay FlatBuffers/Cap'n Proto until schema evolution pain is real.

Still needed:

- chunk naming and indexing
- alignment and compression policy
- optional checksums
- migration/version strategy
- WebsiteV2 compatibility export level

### GPU Resource Ports

Question: how should graph ports represent GPU textures and buffers?

Recommendation: distinguish CPU frame contracts from runtime GPU handles. Graph serialization should store logical port types and operator params, not raw GPU handles.

Still needed:

- exact `GpuDepthTexture`, `GpuColorTexture`, `GpuPointBuffer`, and `RenderTarget` descriptors
- resource lifetime model
- aliasing/reuse policy

### Scheduler Semantics

Question: should execution be pull-based, push-based, or frame-tick scheduled?

Recommendation: begin with frame-tick scheduling in the app: source produces frames, scheduler runs dirty/realtime operators in order, renderer consumes latest resources. Add pull/lazy behavior only when file playback/export makes it necessary.

Still needed:

- slow-operator policy
- frame dropping vs backpressure
- recorder subscription semantics
- UI parameter update timing

### Performance Targets

Question: what are the first hard targets?

Recommendation for first measurement pass:

- generated fixture: 60 fps at 200k points
- live Kinect v2 source cadence: target 30 fps if hardware/backend allows
- live render: interactive at 100k-250k points
- capture-to-display latency: measure first, then target under 50 ms for preview
- recorder: no visible viewport stall during raw capture

Still needed:

- minimum GPU target
- acceptable export times
- maximum raw capture disk bandwidth
- target point count for performance vs art modes

### Matte Strategy

Question: should empty-room matte run at capture time, prep time, or as a live operator?

Recommendation: make it an operator. It can consume a saved background `DepthFrame`, output a mask, and be used in live, playback, and export paths.

Still needed:

- background capture UX
- threshold units
- morphology pass location
- mask persistence format

### WebsiteV2 Export Level

Question: should the first WebsiteV2 export be rendered media only, compatibility RGBD, lightweight point clips, or all three?

Recommendation: first export rendered still/video plus compatibility RGBD for one short clip. Add binary point clip playback in WebsiteV2 only after the native format stabilizes.

Still needed:

- choose first WebsiteV2 page/route to consume an export
- decide whether WebsiteV2 should learn a new binary loader
- define public manifest fields for project dossiers

### UI State Persistence

Question: how much UI state should be serializable?

Recommendation: serialize graph, operator params, source references, camera views, recorder/export settings, and panel layout. Do not serialize transient device handles, GPU resources, or in-flight worker state.

Still needed:

- project file schema
- preset schema
- migration policy

## Recommended Next Calls

Before coding:

1. Approve or revise `docs/new-architecture-proposal.md`.
2. Pick Milestone 1 as the first implementation sprint.
3. Decide whether the first native app shell is definitively `egui`.
4. Decide whether `point-kinect` should start with old bundle playback only or include live-helper spike work in the same sprint.
5. Create `docs/data-formats.md` during the first implementation sprint, before writing capture/export code.
