# PMCS — Project State

## Project
- Repository: https://github.com/DreamingbullyYT/mc-engine
- Implementation: Rust, from scratch; Android-first with desktop/CI validation.

## Current milestone
**M2 — Vulkan rendering prototype.** Window lifecycle, Vulkan adapter/device, surface, swapchain, clear pass, WGSL triangle, and depth-tested colored cube are implemented in source. The last verified run before world changes passed Linux format, Clippy, tests, and build; Android ARM64 was still running. World state, named block registry, and parity comparison helpers are added; CI is pending for these commits.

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
- CI: Linux format check passed on run 44700299316; Linux Clippy failed due dead-code warnings in AABB/world-coordinate foundation modules; Android ARM64 compile passed on that run.
- Public foundation modules: AABB, world coordinates, event-driven world storage, named block registry, and float parity comparison helper (new; CI pending).\n- Vulkan-only adapter/device setup.
- Vulkan window surface, swapchain, clear and resize configuration.
- Triangle shader and draw call: commit `858a6f4`, CI run `44695883007` passed Linux and Android ARM64.
- Cube geometry, per-face colors, depth texture and depth-tested pipeline are implemented in source; CI run `44700299316` passed Android compile, but Linux lint failure prevented Linux tests/build from running.

## Next
1. Verify CI after public-module lint fix.
2. Add camera matrices and cube rotation/input.
3. Frame pacing and resilient surface recovery.
4. Android runtime/lifecycle testing on device.
5. Begin parity harness and world/block foundations, with test fixtures and evidence.
