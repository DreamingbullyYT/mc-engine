# Initial Engine Architecture (Vanilla Phase)

This architecture is a small modular monolith. Do not split into crates unless compile-time isolation, platform builds, or testing materially benefit.

See [ENGINE_INTEGRATION_STRATEGY.md](ENGINE_INTEGRATION_STRATEGY.md) for the source-project research, reuse/license gate, parity system, and planned subsystem boundaries.

## Dependency direction
```
app
 ├── platform (window, input, lifecycle, filesystem)
 ├── renderer (GPU resources, shaders, draw submission)
 ├── assets (resource-pack/vanilla asset decoding and lookup)
 └── game
      ├── world (blocks, states, chunks, dimensions)
      ├── simulation (tick, entities, physics)
      ├── player (movement, interaction)
      └── client (menus, HUD, inventory, session)
```
Game/world/simulation must not depend on winit, wgpu, Android, or OS APIs. Platform and renderer adapt interfaces upward. Vanilla parity is the only gameplay scope until a playable single-player loop exists; mod API is deferred.

## Module contracts
- `platform`: window, lifecycle events, input snapshots, file paths, monotonic time. No game rules.
- `renderer`: GPU adapter/device/surface, resource lifetime, render passes, mesh buffers, texture upload. No world mutation.
- `assets`: resource location, pack priority, decode/cache; platform provides file IO.
- `world`: immutable definitions and world data; block state identity; chunk storage and dimension data.
- `simulation`: deterministic tick boundary; entity/block updates and physics.
- `player`: controls, camera, raycast interaction, movement/collision.
- `client`: state machine for title screen, world loading, pause, HUD, inventory, session.
- `app`: bootstrap, state orchestration, shutdown.
- `collision`: pure geometry and movement resolution over caller-supplied world-space obstacle AABBs.
- `collision_world`: read-only broadphase that gathers shape boxes from loaded world cells. It requires an explicit state-to-shape resolver and reports unloaded cells or missing mappings instead of silently treating them as empty.
- `collision_shape_registry`: explicit mapping from block-state IDs to immutable local collision shapes; missing entries are distinct from registered empty shapes.

## Modularization and compatibility rules
- Use the planned subsystem boundaries as ownership boundaries, not a requirement to create a Cargo crate for every folder.
- Keep interfaces narrow and stable; public functions, hooks/events, callback order, state transitions, and data contracts must remain unchanged during optimization unless a separately approved decision says otherwise.
- Prefer reducing duplication through private helpers and consolidating repeated logic. Keep code idiomatic and readable; never minify source to lower line count.
- Platform-specific implementations stay behind platform interfaces; renderer reads world snapshots/meshes and cannot mutate world/game state.
- Study reference-engine strengths as design inputs, not as a reason to merge their codebases or dependencies.
- Collision geometry primitives are not parity claims. Validate block-state shapes, entity movement axis order, stepping, borders, fluids, and unloaded-chunk policy against the target Minecraft version before integrating them as vanilla behavior.

## Testing boundaries
- Unit tests for parsing, block-state lookup, chunk indexing, collision, deterministic simulation.
- Golden/reference tests may use legitimate official runtime/metadata/assets fetched temporarily; don't commit proprietary binaries/assets.
- Integration tests are headless where possible; GPU/device tests remain separate.
- Each subsystem has a narrow public interface and internal implementation; avoid speculative plugin hooks now.

## Initial implementation order
1. App/platform/GPU smoke test.
2. Asset/resource-location + pack loading.
3. Block definitions/states and chunk data.
4. Chunk meshing and rendering.
5. World generation and player camera/movement.
6. Interaction, inventory, UI, persistence; reach a basic single-player loop.
