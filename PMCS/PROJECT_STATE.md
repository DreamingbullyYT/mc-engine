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

Platform skeleton and Vulkan adapter/device initialization prototype are implemented; render surface and drawing are next.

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

## Current implementation
- Rust bootstrap plus desktop window lifecycle prototype (`winit` ApplicationHandler)
- CI workflow: format, clippy, tests, build
- Bootstrap smoke test
- Desktop window/event-loop prototype
- Prototype dependencies: wgpu 30.0.2 (Vulkan + WGSL only), winit 0.30.13
- CI includes Android ARM64 cross-compilation; earlier CI fixes addressed Wayland system dependency and obsolete Android SDK `tools` package.
- Vulkan-only renderer prototype: adapter discovery, adapter details/limits logging, logical device request, and backend-selection unit test.
- CI identified wgpu 30 API mismatches: `InstanceDescriptor` constructor, `apply_limit_buckets`, and the associated `enabled_backend_features()` function. Fixed in commit `398377b` (2026-11-20). Fresh CI is queued; don't consider Vulkan validated until Linux and Android pass.

## Immediate next steps
1. Confirm CI for commit `398377b` passes Linux and Android ARM64.
2. If CI fails, inspect logs and fix before adding rendering functionality.
3. Connect the window to a Vulkan surface; configure swapchain; render clear color.
4. Render a triangle; handle resize/surface recreation.
5. Test runtime on Android device and record GPU/API capability.
6. Verify target-version technical requirements and licensing constraints.
7. Begin vanilla parity specification.
