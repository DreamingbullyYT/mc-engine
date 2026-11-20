# PMCS — Project State

## Project
- Repository: https://github.com/DreamingbullyYT/mc-engine
- Implementation: Rust, from scratch; Android-first with desktop/CI validation.

## Current milestone
**M2 — Vulkan rendering prototype**

Window lifecycle, Vulkan adapter/device, surface, swapchain, clear pass, and a WGSL triangle are implemented. CI passed on Linux and Android ARM64 for commit `858a6f4`. A depth-tested colored cube is now implemented and awaits CI.

## Objective
Build a playable vanilla Minecraft Java Edition experience first. The custom modding API is deferred until vanilla is playable.

## Target baseline
Minecraft Java Edition 26.3 is proposed; version/runtime details still need confirming.

## Decisions
- Independent implementation; do not depend on Horizon or clone proprietary code/architecture.
- Keep code small while preserving correctness and behavior.
- Avoid unnecessary dependencies and validate each milestone in CI.
- Use Mojang assets only through legitimate access; do not redistribute.
- Modding API deferred until vanilla engine playable.

## Verified
- Rust bootstrap, desktop lifecycle, platform boundary.
- CI: Linux format, clippy, tests, build; Android ARM64 compile.
- Vulkan-only adapter/device setup.
- Vulkan window surface, swapchain, clear and resize configuration.
- Triangle shader and draw call: commit `858a6f4`, CI run `44695883007` passed Linux and Android ARM64.
- Cube geometry, per-face colors, depth texture and depth-tested pipeline: commit `be0d6e9`; CI pending.

## Next
1. Validate cube pipeline CI and fix any errors.
2. Add camera matrices and cube rotation/input.
3. Frame pacing and resilient surface recovery.
4. Android runtime/lifecycle testing on device.
5. Start vanilla foundations: block/state model, chunk storage, mesh and world.
