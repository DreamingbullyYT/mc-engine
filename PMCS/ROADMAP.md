# Roadmap

## M0 — Project definition
- [x] Repository and PMCS
- [x] Reference strategy (official metadata/CDN, temporary verified downloads)
- [x] Minecraft 26.3 reference metadata validation in CI
- [x] Surface + clear pass validation
- [x] Triangle pipeline/draw validation (Linux + Android ARM64)
- [ ] Lock technical baseline
- [x] Modular integration and parity strategy drafted
- [ ] Audit reference-project licenses and provenance before code reuse

## M1 — Buildable skeleton
- [x] Rust scaffold
- [x] CI format, lint, tests, build (currently needs CI revalidation after lint failure)
- [ ] Logging/config/error handling
- [x] Platform abstraction
- [x] Desktop startup/shutdown

## M2 — Rendering prototype
- [x] Desktop window and lifecycle
- [x] Vulkan adapter/device CI
- [x] Surface/swapchain + clear
- [x] Triangle draw
- [x] Depth-tested colored cube source implementation
- [ ] CI verification of cube + foundations
- [ ] Camera and controls
- [ ] Frame pacing
- [ ] Robust surface recovery
- [ ] Android runtime lifecycle and hardware test
- [ ] Textured cube

## M3 — Playable vanilla foundation
- [ ] Parity harness and reference evidence ledger\n- [x] Initial world state/event model (CI pending; behavior not yet reference-validated)\n- [x] Initial named block registry (runtime IDs; CI pending, not vanilla registry parity)\n- [x] Float parity comparison utility with absolute/relative tolerance (reference fixtures still needed)
- [ ] Asset/resource loading
- [ ] Block/state representation
- [ ] Chunk storage and mesh generation
- [ ] World rendering
- [ ] Terrain generation
- [ ] Player movement/camera
- [ ] Collision/interaction
- [ ] Breaking/placing blocks
- [ ] Basic inventory/UI
- [ ] Save/load
- [ ] Menus
- [ ] First playable single-player world

## M4 — Vanilla parity expansion
- [ ] Entities/AI, crafting/progression, lighting/environment, redstone, biomes/dimensions, audio, multiplayer scope, regression/parity tests

## M5 — Modding API
Deferred until vanilla is playable: specification, hooks/events/registries, lifecycle/compatibility, tests and examples.
