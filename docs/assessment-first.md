# Assessment First

## Purpose

The first serious pass in this repo should be a deep review of the WebsiteV2 Point Engine and Kinect pipeline.

The goal is not nostalgia and not a 1:1 rewrite. The goal is to understand the old system well enough to design a better one.

## Old System Location

```text
/home/caden/projects/WebsiteV2
```

## Review Questions

### Product and Workflow

- What does the current Point Engine already do well?
- Which controls/features actually support creative look-dev?
- Which features are demo-specific and should not be first-class engine concepts?
- What does the live Kinect workflow need to feel like an instrument?
- What should recording, review, export, and preset management feel like?

### Architecture

- Where are responsibilities mixed together?
- Which modules are reusable engine concepts?
- Which modules are Svelte/browser-specific shells?
- Which data contracts are worth preserving?
- Where should the new Rust engine draw boundaries between core, GPU, Kinect, UI, graph, and IO?

### Rendering and GPU

- How does the current WebGL/Three renderer represent samples?
- Which uniforms/effects are useful as future operators?
- Where are WebGL/browser limits shaping bad decisions?
- Which work should move to compute shaders?
- What data should stay resident on the GPU?

### Kinect and Live Input

- How does live Kinect capture flow today?
- What does Python own?
- What does the C++ helper own?
- What does TypeScript live-preview prep own?
- What should become native Rust?
- What should remain a bridge or temporary compatibility layer?

### Data and Formats

- What are the current frame formats?
- How are RGBD, point sequences, and live preview frames encoded?
- Which formats can WebsiteV2 keep consuming?
- What should a versioned native export format look like?

### Extensibility

- Where would plugins/operators fit?
- What should be statically compiled first?
- What could later be loaded dynamically?
- How should parameters, presets, and UI controls be described?
- How should custom nodes/effects be added without rewriting the app?

### Testing and Tooling

- Which old tests cover important contracts?
- What core math needs golden tests in Rust?
- What deterministic sample inputs are needed before live hardware work?
- What should be benchmarked from day one?

## Files To Inspect First

```text
/home/caden/projects/WebsiteV2/AGENTS.md
/home/caden/projects/WebsiteV2/dev/active/phase-2-kinect-prep/context.md
/home/caden/projects/WebsiteV2/dev/active/phase-2-kinect-prep/kinect-depth-pipeline-plan.md
/home/caden/projects/WebsiteV2/dev/active/phase-2-kinect-prep/architecture.md
/home/caden/projects/WebsiteV2/dev/active/project-staff-review/review.md
/home/caden/projects/WebsiteV2/src/lib/demo/PointEngineDemo.svelte
/home/caden/projects/WebsiteV2/src/lib/demo/PointEngineRuntimeView.svelte
/home/caden/projects/WebsiteV2/src/lib/demo/liveKinectPreview.ts
/home/caden/projects/WebsiteV2/src/lib/demo/sequenceLooks.ts
/home/caden/projects/WebsiteV2/src/lib/engine/core/
/home/caden/projects/WebsiteV2/src/lib/engine/ingest/
/home/caden/projects/WebsiteV2/src/lib/engine/render/
/home/caden/projects/WebsiteV2/src/lib/ui/Controls.svelte
/home/caden/projects/WebsiteV2/src/lib/capture/
/home/caden/projects/WebsiteV2/src/lib/server/captureControl.ts
/home/caden/projects/WebsiteV2/src/routes/(main)/capture-control/+page.svelte
/home/caden/projects/WebsiteV2/python/kinect_capture/
/home/caden/projects/WebsiteV2/cpp/kinect_capture/kinect_capture_helper.cpp
/home/caden/projects/WebsiteV2/tests/demo/
/home/caden/projects/WebsiteV2/tests/engine/
/home/caden/projects/WebsiteV2/tests/server/
```

## Expected Assessment Output

Create or update:

```text
docs/old-engine-audit.md
docs/new-architecture-proposal.md
docs/implementation-roadmap.md
docs/open-decisions.md
```

The audit should cover:

- what to keep
- what to replace
- missing abstractions
- performance risks
- plugin/dataflow opportunities
- first implementation milestone
- risks and unknowns

## Stop Condition

Do not start the Rust implementation until the architecture proposal and roadmap are coherent enough to guide a long sprint.

