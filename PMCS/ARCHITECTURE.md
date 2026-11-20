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
- `client`: state machine for title screen, world loading, pause, HUD, inventory.
- `app`: bootstrap, state orchestration, shutdown.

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
