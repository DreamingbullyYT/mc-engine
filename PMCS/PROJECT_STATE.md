# PMCS — Project State

## Project
- Repository: https://github.com/DreamingbullyYT/mc-engine
- Project name: mc-engine
- Engine implementation: from scratch
- Primary implementation language: Rust
- Target platforms: Android and desktop development/test host
- Android-first runtime priorities, but development and initial validation happen on desktop/CI.

## Current milestone
**M0 — Definition and repository bootstrap / graphics prototype validation**

Rust bootstrap, desktop window lifecycle, Vulkan adapter/device, window surface, swapchain configuration, and clear pass are implemented. Linux and Android ARM64 CI passed for the surface/clear milestone. A first triangle pipeline/draw has just been added and awaits CI.

## Current objective
Build a playable vanilla Minecraft Java Edition experience first. The custom modding API is deferred until the vanilla engine is playable and validated.

## Target baseline
Minecraft Java Edition 26.3 is the proposed baseline. Confirm version metadata, protocol/runtime requirements, and reference availability before locking this specification.

## Decisions
- Start from scratch; do not depend on Horizon or its engine architecture.
- Study other implementations only to understand difficult systems; write our own implementation.
- Do not copy code or create structural/conceptual clones of proprietary implementation.
- Simplify code when it preserves all behavior, correctness, hooks (future), compatibility, and maintainability.
- No unnecessary dependencies.
- Build in small verified milestones; CI tests every meaningful change.
- Use official game assets only from legitimate sources and do not redistribute proprietary assets.
- API/modding work comes after vanilla functionality.

## Verified implementation
- Rust bootstrap, desktop window lifecycle, platform boundary.
- CI workflow: format, clippy, tests, build; Android ARM64 crosscompile.
- Vulkan-only adapter/device initialization, API usage fixed for wgpu 30.0.2.
- Commit `398377b` CI passed (Linux checks and Android ARM64 compile).
- Window-compatible Vulkan surface, configuration, clear-color pass, resize updates and frame presentation.
- CI run `44692270044` on commit `4bd63c5` passed Linux format/lint/test/build and Android ARM64 compile.
- Initial WGSL triangle shader and render pipeline added in commit `9f6b80f`; its CI validation is pending.
- Android runtime entry/lifecycle integration remains pending.

## Immediate next steps
1. Verify CI for the first triangle pipeline on Linux and Android ARM64.
2. Fix any compile/lint errors and rerun CI.
3. Add surface lost/outdated recovery and frame pacing.
4. Test runtime on Android device; integrate Android lifecycle/window surface.
5. Verify target-version technical requirements and licensing constraints.
6. Begin vanilla parity specification.
