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
- [x] CI format, lint, tests, build
- [ ] Logging/config/error handling
- [x] Platform abstraction
- [x] Desktop startup/shutdown

## M2 — Rendering prototype
- [x] Desktop window and lifecycle
- [x] Boot into title/menu UI (prototype; not vanilla assets/parity)
- [x] Mouse hover/click + Escape/back + Quit handling
- [x] Options/video placeholder navigation
- [x] Keyboard focus/navigation (Up/Down/Enter/Escape)
- [x] Vulkan-only adapter/device CI
- [x] Surface/swapchain + clear
- [x] Triangle draw
- [x] Depth-tested colored cube source implementation
- [ ] Camera and controls
- [ ] Frame pacing
- [ ] Robust surface recovery
- [ ] Android runtime lifecycle and hardware test
- [ ] Textured cube

## M3 — Playable vanilla foundation
- [x] Collision-shape fixture format and synthetic geometry sanity tests (not vanilla parity)
- [ ] Parity harness and reference evidence ledger
- [x] Initial world state/event model (not yet reference-validated)
- [x] Initial named block registry (runtime IDs; not vanilla registry parity)
- [x] Float parity comparison utility (reference fixtures still needed)
- [x] Generic AABB ray-intersection math (not Minecraft targeting parity)
- [x] Voxel DDA traversal over loaded world cells (not vanilla targeting parity)
- [x] Generic block-local multi-AABB collision shapes (not yet mapped to vanilla block states)
- [x] Generic swept-AABB axis resolution and sliding (not yet vanilla entity-movement parity)
- [x] Generic collision obstacle gathering from loaded world cells with explicit state-shape resolver and unloaded/missing-state errors
- [x] Explicit state-to-shape registry with missing vs empty-state distinction
- [ ] Vanilla collision-shape mapping and chunk-boundary policy
- [ ] Vanilla block-state-to-collision-shape mapping from reference observations
- [ ] Vanilla movement ordering, step height, border and unloaded-chunk behavior
- [x] Initial layered resource manager (namespaced IDs, overlays, safe paths)\n- [x] Launcher version asset-index descriptor parsing\n- [x] Asset-index JSON integrity verification (SHA-1)\n- [x] Hashed asset object lookup with size/SHA-1 verification (CI pending)\n- [x] PNG decode to RGBA texture data (not yet wired to renderer; CI pending)\n- [ ] Minecraft asset-index discovery/downloading and renderer integration
- [ ] Block/state representation
- [x] Chunk storage prototype (adaptive sparse/dense section storage; not vanilla palette parity)
- [x] Generic full-opaque-cube section mesher prototype (synthetic tests; no models/textures/lighting/parity)
- [x] Adapted block-model JSON schema subset (MCRE MIT; provenance/license recorded; no parity)
- [x] Model parent inheritance (new resolver; CI pending)\n- [ ] Blockstate variant/multipart resolution
- [ ] Vanilla block-model meshing, atlas UVs, lighting/AO, fluids and partial/cutout/translucent geometry
- [ ] World rendering
- [ ] Terrain generation
- [ ] Player movement/camera integration
- [ ] Collision/interaction parity fixtures
- [ ] Breaking/placing blocks
- [ ] Basic inventory/UI
- [ ] Save/load
- [ ] Vanilla menus and game-state integration (prototype title UI exists)
- [ ] First playable single-player world

## M4 — Vanilla parity expansion
- [ ] Entities/AI, crafting/progression, lighting/environment, redstone, biomes/dimensions, audio, multiplayer scope, regression/parity tests

## M5 — Modding API
Deferred until vanilla is playable: specification, hooks/events/registries, lifecycle/compatibility, tests and examples.

- [x] Vendor Horizon blockstate and vanilla RNG modules (0003; LGPL; local tests only)
- [ ] Vendor Horizon model/resolve/bake with loaders cut, replace model_json.rs
