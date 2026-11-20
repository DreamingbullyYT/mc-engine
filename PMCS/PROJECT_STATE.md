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

Rust bootstrap and desktop window prototype are in place. Vulkan adapter/device code passed CI. The next prototype now creates a window-compatible Vulkan surface and clears each frame; this is awaiting CI validation.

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
- Renderer now creates a window-compatible surface, configures it, clears to a dark blue color, and presents frames.
- Desktop event loop requests redraws and handles resize; Android runtime entry remains pending.
- Surface/clear implementation commits: `17e3ec9`, `5eb05c9`, `ced2af9`; latest CI is pending.

## Immediate next steps
1. Verify CI for surface + clear implementation on Linux and Android ARM64.
2. Fix any compile/lint errors and rerun CI.
3. Add a simple triangle pipeline and draw it.
4. Handle surface lost/outdated recovery and frame pacing.
5. Test runtime on Android device; integrate Android lifecycle/window surface.
6. Verify target-version technical requirements and licensing constraints.
7. Begin vanilla parity specification.
