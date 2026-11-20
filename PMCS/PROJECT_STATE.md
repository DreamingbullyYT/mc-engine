# PMCS — Project State

## Project
- Repository: https://github.com/DreamingbullyYT/mc-engine
- Implementation: Rust, from scratch; Android-first with desktop/CI validation.

## Current milestone
**M2 — Vulkan rendering prototype.** Desktop Vulkan lifecycle, surface/swapchain, clear pass, triangle, and depth-tested colored cube are in source. CI has now verified the world foundations on Linux and Android ARM64. Generic ray/AABB geometry, voxel DDA traversal, and local multi-box collision-shape primitives have been added; vanilla targeting and collision semantics are not yet verified.

## Objective
Build a playable vanilla Minecraft Java Edition experience first. The custom modding API is deferred until vanilla is playable.

## Target baseline
Minecraft Java Edition 26.3 is proposed; version/runtime details still need confirming.

## Decisions
- Independent implementation; do not depend on Horizon or clone proprietary code/architecture.
- Keep code small while preserving correctness and behavior.
- Modular subsystem boundaries; remain a modular monolith until splitting into crates brings measurable benefit.
- Study independent Rust projects; selective code reuse is only permitted after exact license/provenance audit and project license decision. See `ENGINE_INTEGRATION_STRATEGY.md`.
- Avoid unnecessary dependencies and validate each milestone in CI.
- Use Mojang assets only through legitimate access; do not redistribute.
- Modding API deferred until vanilla engine playable.

## Verified
- Rust bootstrap, desktop lifecycle, platform boundary.
- CI run 44708854067 on commit `8ea2884`: Linux **success**, Android ARM64 **success**. Linux tests: 22 passed.
- Public foundations: AABB, world coordinates, event-driven sparse chunk world, named block registry, float parity comparison helper.
- Vulkan adapter/device, window surface/swapchain, clear and resize configuration.
- Triangle shader/draw and depth-tested cube are source-implemented; device-level runtime tests still pending.
- Ray/AABB math and voxel traversal: implemented with tests; vanilla reach/selection rules are not reference-validated yet.

## Next
1. Map observed block states to local collision shapes using controlled Minecraft 26.3 reference observations.
2. Add swept-AABB player movement and collision resolution against loaded world blocks.
3. Camera/player movement and Android runtime lifecycle integration.
4. Build parity fixtures for collision, targeting, and movement from controlled reference observations.
