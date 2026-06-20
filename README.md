# Point Cloud Engine

Rust-native point cloud engine and local creative tool for Kinect/depth-driven visuals.

This repo is intentionally separate from WebsiteV2. WebsiteV2 proved the direction and remains the portfolio/showcase surface; this repo is where the serious native engine should be designed and built.

## Current Phase

Milestone 1 implementation foundation.

The repo now has a small Rust workspace with `point-core`, `point-gpu`, and `point-app`. The first runnable prototype renders deterministic no-hardware RGBD fixture data through a native WGPU point renderer.

Live Kinect capture is intentionally not implemented yet.

## Source Material

Old implementation:

```text
/home/caden/projects/WebsiteV2
```

Git remote:

```text
git@github.com:caden-calderon/Point-cloud-engine.git
```

## Target

A local Rust/WGPU creative system for:

- live Kinect depth/color input
- point cloud rendering
- GPU effects
- operator/plugin-based dataflow
- highly adjustable looks and behavior
- presets
- recording and playback
- export into WebsiteV2

## Start Here

Read these docs first:

- `docs/implementation-notes.md`
- `docs/architecture-principles.md`
- `docs/old-engine-audit.md`
- `docs/new-architecture-proposal.md`
- `docs/implementation-roadmap.md`
- `docs/repo-layout-proposal.md`
- `docs/website-integration.md`
- `prompts/old-engine-assessment-goal.md`

## Run The Prototype

```bash
cargo run -p point-app
```

Generate a deterministic smoke screenshot:

```bash
cargo run -p point-app -- --screenshot target/pce-smoke.png --frame 42 --width 1280 --height 720
```

## Near-Term Rule

Keep the first implementation path no-hardware and contract-first. Do not add live Kinect capture until the generated fixture path, CPU oracle math, WGPU rendering, and GPU depth-to-point compute seam are trustworthy.
