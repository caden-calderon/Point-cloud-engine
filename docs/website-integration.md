# WebsiteV2 Integration

## Position

WebsiteV2 should remain a presentation and playback surface.

The new native engine should author visuals, captures, clips, presets, and exports. WebsiteV2 should consume those outputs without depending on native runtime internals.

## Old Repo

```text
/home/caden/projects/WebsiteV2
```

## Initial Integration Strategy

Use exported artifacts first.

```text
point-cloud-export-v1/
  manifest.json
  preview.mp4
  stills/
  frames/
  thumbnails/
  presets/
```

The manifest should include:

- format version
- source type
- capture timestamp
- coordinate space
- frame count
- dimensions or point counts
- color/depth encoding
- look/preset metadata
- camera framing defaults
- browser compatibility notes

## Why Not Direct Coupling

Avoid early submodules or source imports because:

- native dependencies will be heavier than WebsiteV2 needs
- the Rust app will move faster than the public site
- WebsiteV2 should stay deployable even when native experiments are broken
- exported media/data is easier to version and review

## Later Options

Possible future integration paths:

- `point-wasm` for lightweight browser playback/prep
- npm package with generated web bindings
- submodule only if direct source coupling becomes genuinely useful
- local dev bridge for live previews, but not as the public architecture

## WebsiteV2 Responsibilities

WebsiteV2 can own:

- project pages
- selected interactive viewers
- screenshots and videos
- clip playback
- public writing about the engine
- launch links/downloads

It should not own:

- live Kinect capture
- native GPU effect authoring
- operator graph execution for live performance
- device calibration
- recording/review workflow

