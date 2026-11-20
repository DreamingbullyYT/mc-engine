# PMCS — Project State

## Project
- Repository: https://github.com/DreamingbullyYT/mc-engine
- Project name: mc-engine
- Engine implementation: from scratch
- Primary implementation language: Rust (initial choice; validate with a small CI prototype)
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
- Desktop window/event-loop prototype (CI verification pending)
- Prototype dependencies: wgpu 30.0.2 (Vulkan + WGSL only), winit 0.30.13
- CI now includes Android ARM64 cross-compilation; earlier CI attempts exposed and fixes were committed for missing Wayland system dependency and deprecated Android SDK `tools` package (latest run completed successfully on Linux and Android ARM64)

## Next actions
1. Validate CI on GitHub Actions for desktop window prototype.
2. Verify target-version technical requirements and licensing constraints.
3. Select and validate platform/windowing and graphics technology with a prototype.
4. Start a technical specification for vanilla parity
