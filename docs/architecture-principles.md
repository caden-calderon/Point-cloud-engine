# Architecture Principles

## Core Bet

Point Cloud Engine should be a native Rust/WGPU creative system, not a web demo translated into Rust.

Rust gives control, strong types, memory safety, and native deployment. The biggest performance wins should come from GPU-first dataflow, persistent resources, and careful frame contracts.

## Product Model

The engine should feel like an instrument:

- fast viewport
- direct manipulation
- live sliders
- presets
- record/review
- timeline/playback
- effects that can be chained and recombined
- point behavior that can be art-directed without code changes

## System Layers

Recommended conceptual layers:

```text
sources
  -> frame model
  -> operator graph
  -> scheduler
  -> CPU/GPU resources
  -> render/output
  -> UI controls
  -> record/export
```

## Plugin and Operator Direction

The adaptable system should be operator-first.

An operator should declare:

- id
- display name
- category
- input ports
- output ports
- parameter schema
- CPU/GPU execution path
- resource needs
- realtime safety notes

Operator categories:

- source: Kinect, file, generated depth, image, mesh
- geometry: depth-to-points, transform, decimate, crop, mask
- behavior: noise, fields, trails, attractors, velocity
- color: gradient, LUT, RGBD color, procedural color, bloom/glow prep
- render: point sprites, splats, instancing, post-process
- output: recorder, still export, WebsiteV2 export, stream

Start with statically compiled Rust operators and a registry.

Do not rush dynamic plugin loading. Rust has no stable native ABI for arbitrary trait objects. Better progression:

1. Static in-process operator registry.
2. Serialized graph and parameter schemas.
3. Optional crate-based extension model.
4. Later: dynamic plugins through a stable C ABI or WASM plugin host if the need is real.

## Data Contracts

Name all frame types clearly:

```text
DepthFrame
ColorFrame
RgbdFrame
PointCloudFrame
MaskFrame
VelocityFrame
TrailFrame
```

Every frame should carry:

- dimensions or point count
- timestamp
- coordinate space
- format/encoding
- source/provenance where useful

Kinect depth should remain metric. Avoid hiding camera-space conversion inside random shaders or UI settings.

## Coordinate Spaces

Use explicit names:

- `kinect_depth_camera_meters`
- `engine_world`
- `view_space`
- `clip_space`

Axis flips and transforms should be named and tested.

## GPU Strategy

Prefer:

- `wgpu`
- WGSL compute for depth-to-point and live effects
- persistent GPU buffers and textures
- ring buffers for live frame resources
- explicit upload points
- GPU timing metrics

Avoid:

- rebuilding huge CPU point arrays every frame after the prototype
- one monolithic shader
- hidden conversions in UI code
- browser-era compromises in native code

## UI Strategy

Keep the engine UI-independent.

Likely first shell:

- `egui` for fast native controls and iteration
- `wgpu` viewport integration

Possible later shell:

- Tauri/Svelte if the tool needs a highly custom interface

The operator graph, data model, renderer, and IO should not depend on either UI shell.

## Website Strategy

WebsiteV2 is a consumer, not the live engine.

The native app should export:

- stills
- rendered videos
- point/RGBD clips
- metadata
- preset/look definitions

WebsiteV2 should present those assets and optionally run lightweight playback. Browser/WebAssembly support can come later as a subset, not the architecture driver.

