# Old Engine Assessment Goal Prompt

Copy/paste this into a fresh agent when you want the first real planning sprint.

```text
/goal Assess the old WebsiteV2 Point Engine/Kinect system and design the new point-cloud-engine architecture before writing implementation code.

Current repo:
/home/caden/projects/point-cloud-engine

Old source repo to study:
/home/caden/projects/WebsiteV2

Important: do not implement the Rust engine yet. This sprint is assessment and architecture planning. The new engine should not be a 1:1 copy. It should learn from the old system and design a better Rust/WGPU-native, plugin-friendly, highly customizable architecture for live Kinect point-cloud work.

Read first:
1. /home/caden/projects/point-cloud-engine/AGENTS.md
2. /home/caden/projects/point-cloud-engine/README.md
3. /home/caden/projects/point-cloud-engine/docs/assessment-first.md
4. /home/caden/projects/point-cloud-engine/docs/architecture-principles.md
5. /home/caden/projects/point-cloud-engine/docs/repo-layout-proposal.md
6. /home/caden/projects/point-cloud-engine/docs/website-integration.md
7. /home/caden/projects/point-cloud-engine/docs/open-decisions.md

Then study the old WebsiteV2 implementation:
- /home/caden/projects/WebsiteV2/AGENTS.md
- /home/caden/projects/WebsiteV2/dev/active/phase-2-kinect-prep/context.md
- /home/caden/projects/WebsiteV2/dev/active/phase-2-kinect-prep/kinect-depth-pipeline-plan.md
- /home/caden/projects/WebsiteV2/dev/active/phase-2-kinect-prep/architecture.md
- /home/caden/projects/WebsiteV2/dev/active/project-staff-review/review.md
- /home/caden/projects/WebsiteV2/src/lib/demo/PointEngineDemo.svelte
- /home/caden/projects/WebsiteV2/src/lib/demo/PointEngineRuntimeView.svelte
- /home/caden/projects/WebsiteV2/src/lib/demo/liveKinectPreview.ts
- /home/caden/projects/WebsiteV2/src/lib/demo/sequenceLooks.ts
- /home/caden/projects/WebsiteV2/src/lib/engine/
- /home/caden/projects/WebsiteV2/src/lib/ui/Controls.svelte
- /home/caden/projects/WebsiteV2/src/lib/capture/
- /home/caden/projects/WebsiteV2/src/routes/(main)/capture-control/+page.svelte
- /home/caden/projects/WebsiteV2/python/kinect_capture/
- /home/caden/projects/WebsiteV2/cpp/kinect_capture/kinect_capture_helper.cpp
- /home/caden/projects/WebsiteV2/tests/demo/
- /home/caden/projects/WebsiteV2/tests/engine/
- /home/caden/projects/WebsiteV2/tests/server/

Deliverables in /home/caden/projects/point-cloud-engine:
1. docs/old-engine-audit.md
   - what works
   - what does not scale
   - mixed responsibilities
   - performance bottlenecks
   - features worth preserving
   - features to redesign
   - tests/contracts worth porting

2. docs/new-architecture-proposal.md
   - Rust crate layout
   - data/frame contracts
   - Kinect/live input architecture
   - GPU/WGPU architecture
   - plugin/operator graph model
   - UI shell strategy
   - recording/export strategy
   - WebsiteV2 integration contract

3. docs/implementation-roadmap.md
   - staged milestones
   - first no-hardware prototype
   - first live Kinect prototype
   - first operator/effects sprint
   - first WebsiteV2 export sprint
   - validation and benchmarks per milestone

4. docs/open-decisions.md
   - update this with decisions made, still-open questions, and recommended next calls

Rules:
- Think like a staff engineer and creative technologist.
- Challenge the old architecture.
- Preserve good contracts and proven visual ideas.
- Prefer plugin/adaptable/operator systems where they reduce future friction.
- Do not over-abstract before the first renderer/capture path, but design the seams clearly.
- Do not write production Rust code in this sprint unless explicitly asked after the docs are complete.
```

