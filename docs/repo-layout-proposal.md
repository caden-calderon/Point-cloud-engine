# Repo Layout Proposal

This is a starting hypothesis, not a commandment. The first assessment sprint should adjust it after reading the old engine carefully.

```text
point-cloud-engine/
  AGENTS.md
  README.md
  Cargo.toml
  crates/
    point-core/
    point-gpu/
    point-graph/
    point-kinect/
    point-io/
    point-ui/
    point-app/
    point-wasm/
  docs/
    assessment-first.md
    architecture-principles.md
    old-engine-audit.md
    new-architecture-proposal.md
    implementation-roadmap.md
    website-integration.md
    data-formats.md
    open-decisions.md
  prompts/
    old-engine-assessment-goal.md
  assets/
    samples/
    presets/
    shaders/
  tools/
    capture-converters/
    export-inspectors/
    benchmarks/
```

## Crate Sketch

### `point-core`

Owns portable engine contracts:

- frame types
- camera intrinsics/extrinsics
- coordinate spaces
- point formats
- parameter schemas
- basic CPU math
- serialization types shared by other crates

### `point-gpu`

Owns GPU abstractions:

- `wgpu` setup helpers
- render pipelines
- compute pipelines
- GPU buffer/texture resources
- point rendering
- post-processing hooks
- timing/profiling helpers

### `point-graph`

Owns the operator model:

- node definitions
- typed ports
- graph execution
- operator registry
- parameter updates
- preset/graph serialization

### `point-kinect`

Owns native live device input:

- device probing
- capture start/stop
- depth/color frames
- registration
- calibration/intrinsics
- compatibility bridge to the old helper if useful

### `point-io`

Owns persistence:

- raw captures
- edited clips
- WebsiteV2 exports
- binary frame chunks
- manifests
- still/video export hooks

### `point-ui`

Owns reusable UI concepts:

- panel state
- parameter controls
- preset browser model
- recorder/review model

It should not own core engine logic.

### `point-app`

Native app entrypoint:

- window
- viewport
- UI shell
- app state
- command routing

### `point-wasm`

Optional later browser subset:

- selected `point-core` APIs
- playback helpers
- no native Kinect ownership
- no requirement to run the full operator graph

## First Layout Decision

Do not create every crate just because this document lists it. The first implementation sprint can start smaller after the assessment:

```text
point-core
point-gpu
point-app
```

Then split into `point-graph`, `point-kinect`, and `point-io` when the boundaries become real.

