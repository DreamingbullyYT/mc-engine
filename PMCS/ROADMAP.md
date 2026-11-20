# Roadmap

## M0 — Project definition
- [x] Repository and PMCS
- [x] Reference strategy (official metadata/CDN, temporary verified downloads)
- [x] Minecraft 26.3 reference metadata validation in CI
- [x] Surface + clear pass validation
- [x] Triangle pipeline/draw validation (Linux + Android ARM64)
- [ ] Lock technical baseline

## M1 — Buildable skeleton
- [x] Rust scaffold
- [x] CI format, lint, tests, build
- [ ] Logging/config/error handling
- [x] Platform abstraction
- [x] Desktop startup/shutdown

## M2 — Rendering prototype
- [x] Desktop window and lifecycle
- [x] Vulkan adapter/device CI
- [x] Surface/swapchain + clear
- [x] Triangle draw
- [ ] Depth-tested colored cube (implemented; CI pending)
- [ ] Camera and controls
- [ ] Frame pacing
- [ ] Robust surface recovery
- [ ] Android runtime lifecycle and hardware test
- [ ] Textured cube

## M3 — Playable vanilla foundation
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
