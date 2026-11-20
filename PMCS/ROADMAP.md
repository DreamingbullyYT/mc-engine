# Roadmap

## M0 — Project definition
- [x] Create repository
- [x] Establish initial project rules and PMCS
- [x] Confirm reference strategy (official metadata/CDN; temporary verified downloads)
- [x] Validate Minecraft 26.3 metadata and client reference in CI
- [ ] Validate graphics/platform prototype (CI dependency checks in progress)
- [ ] Validate language/toolchain and graphics/platform prototype (draft in PMCS/TECHNICAL_BASELINE.md)

## M1 — Buildable skeleton
- [ ] Rust workspace/build scaffold
- [x] CI compilation and unit-test workflow
- [ ] Logging, config, error handling
- [ ] Platform abstraction boundary
- [x] Minimal desktop executable startup/shutdown

## M2 — Window and rendering prototype
- [ ] Window/input initialization on development host
- [x] GPU/device capability detection (Vulkan adapter/device prototype; CI verification pending)
- [ ] Clear screen
- [ ] Render triangle
- [ ] Render textured cube
- [ ] Camera and frame loop
- [ ] Capture test output and document device requirements

## M3 — Playable vanilla foundation
- [ ] Asset/resource loading
- [ ] Block and state representation
- [ ] Chunk storage and mesh generation
- [ ] World rendering
- [ ] Terrain generation
- [ ] Player movement and camera
- [ ] Collision and interaction
- [ ] Breaking/placing blocks
- [ ] Basic inventory and UI
- [ ] World save/load
- [ ] Main menu and pause menu
- [ ] First playable single-player world

## M4 — Vanilla parity expansion
- [ ] Complete gameplay systems
- [ ] Entities and AI
- [ ] Crafting and progression
- [ ] Lighting and environmental systems
- [ ] Redstone
- [ ] Biomes and dimensions
- [ ] Audio
- [ ] Multiplayer/protocol, according to scope
- [ ] Broad regression and parity testing

## M5 — Modding API
Deferred until the vanilla engine is playable and validated.
- [ ] API specification
- [ ] Hook/event/registry/override design
- [ ] Mod lifecycle and compatibility
- [ ] Tests and example mods
