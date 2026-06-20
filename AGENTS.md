# AGENTS.md - Point Cloud Engine

Owner: Caden
Status: planning-first native rewrite

## Project Direction

This repo is for a new Rust-native point cloud engine and local creative tool.

The goal is not to copy the WebsiteV2 Point Engine line-for-line. The old system is source material: learn what worked, what broke down, what features matter, and where the architecture should become more performant, extensible, plugin-friendly, and customizable.

Think of the target as a focused Kinect/point-cloud instrument: live depth and image input, fast GPU effects, adjustable looks and behavior, recording, playback, export, and eventually a TouchDesigner-like operator graph for point cloud work.

## First Rule

Plan before implementation.

Before writing production code in this repo, perform a thorough assessment of the old WebsiteV2 engine:

- current point cloud rendering path
- Kinect capture/live preview path
- browser/runtime limitations
- data contracts and frame formats
- feature set and UI controls
- tests and debugging hooks
- architectural boundaries
- performance bottlenecks
- good ideas worth preserving
- bad patterns to replace

Old source repo:

```text
/home/caden/projects/WebsiteV2
```

This repo should become the place future agents come first for the new engine's docs, plans, decisions, and eventually code.

## Operating Principles

- Rust-native first.
- GPU-first where it matters.
- Use `wgpu` and WGSL for rendering and compute unless a better reason emerges.
- Make Kinect/live depth local desktop functionality, not browser-owned functionality.
- Keep WebsiteV2 as a downstream showcase/playback/export consumer.
- Prefer plugin/operator architecture over hardcoded feature piles.
- Design for live control: sliders, presets, scenes, parameter modulation, recording, and review.
- Keep data formats versioned from the start.
- Benchmark real frame paths instead of guessing.
- Document why decisions are made.

## Architecture Bias

Favor:

- typed frame/data contracts
- explicit coordinate spaces
- operator graph/dataflow design
- trait-based static plugins first
- dynamic/plugin ABI only after the core is stable
- persistent GPU resources
- minimal CPU/GPU copies
- deterministic sample inputs for tests
- profiling hooks from the beginning

Avoid:

- one giant app component
- one renderer that owns all effects
- browser constraints shaping the native engine
- full-frame CPU point reconstruction every frame once a GPU path is viable
- unversioned clip formats
- UI framework lock-in at the engine layer

## WebsiteV2 Relationship

WebsiteV2 is the old implementation and future presentation surface.

The new engine should export assets and metadata that WebsiteV2 can consume:

- stills
- videos
- point clips
- RGBD/point sequence exports
- presets/look metadata
- project dossier material

Do not require WebsiteV2 to import this repo's native internals during early development. Start with export/import contracts.

## Useful Old-Repo Entry Points

Read these in WebsiteV2 during the assessment phase:

```text
/home/caden/projects/WebsiteV2/AGENTS.md
/home/caden/projects/WebsiteV2/dev/active/phase-2-kinect-prep/context.md
/home/caden/projects/WebsiteV2/dev/active/phase-2-kinect-prep/kinect-depth-pipeline-plan.md
/home/caden/projects/WebsiteV2/dev/active/phase-2-kinect-prep/architecture.md
/home/caden/projects/WebsiteV2/dev/active/project-staff-review/review.md
/home/caden/projects/WebsiteV2/src/lib/demo/PointEngineDemo.svelte
/home/caden/projects/WebsiteV2/src/lib/demo/PointEngineRuntimeView.svelte
/home/caden/projects/WebsiteV2/src/lib/demo/liveKinectPreview.ts
/home/caden/projects/WebsiteV2/src/lib/engine/
/home/caden/projects/WebsiteV2/src/lib/capture/
/home/caden/projects/WebsiteV2/src/routes/(main)/capture-control/
/home/caden/projects/WebsiteV2/python/kinect_capture/
/home/caden/projects/WebsiteV2/cpp/kinect_capture/
/home/caden/projects/WebsiteV2/tests/
```

## Verification Expectations

During planning-only work:

- cite files reviewed
- capture tradeoffs
- update docs

During implementation work:

- run `cargo fmt`
- run `cargo test`
- run `cargo clippy` once meaningful Rust exists
- add focused tests alongside core math/data work
- add repeatable sample inputs before relying on live Kinect hardware

