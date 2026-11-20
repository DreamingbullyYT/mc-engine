# Vanilla reference study / reverse engineering notes

## Rules
- Study observable behavior, not source-code copying or reconstruction of Mojang internals.
- Record version, platform, exact test setup, inputs, outputs, screenshots/logs and confidence.
- Build our own independent implementation and tests; assets are not bundled or redistributed.
- Mark assumptions explicitly; don't call behavior verified until reproduced against the reference client.

## Baseline target
Minecraft Java Edition 26.3 (target). Exact version/build and test environment should be recorded per observation.

## First subsystem: world coordinates

### Working model to validate
- A block occupies a unit cell and world-to-block conversion uses floor (important for negative coordinates).
- Chunk width/depth are 16 blocks; chunk index uses floor division and local coordinate is a non-negative remainder.
- Vertical section slicing uses 16-block sections and a non-negative local Y remainder.

### Independent implementation status
Implemented in `src/world_coords.rs`: float-to-block floor, block-to-chunk mapping, local chunk coordinate, section-local Y. Boundary tests cover -17, -16, -1, 0, 15, 16 and fractional negatives.

### Reference test plan
1. Use a flat test world and coordinates around 0, 15/16, -1/-16/-17.
2. Observe block targeting/placement and chunk transitions (debug/F3 coordinates if available).
3. Confirm player movement crosses boundaries without a one-block discontinuity.
4. Record any version-specific differences and revise tests only with evidence.

## Geometry / ray testing
- Added voxel DDA traversal in `src/voxel_raycast.rs` to visit cells along a normalized ray and query the world storage.
- Returns a hit with block position, state, entry distance, point, and entry-face normal; returns `Unloaded` rather than treating unloaded space as air.
- The traversal uses deterministic X/Y/Z tie-breaking when multiple axes cross at the same distance. This is an implementation choice pending vanilla comparison.
- Tests include positive and negative directions, negative coordinates, unloaded chunk boundaries, range limits, and starting inside a selected block.


- Added a generic slab-based ray/AABB intersection helper in `src/raycast.rs`.
- Directions are normalized internally; hit distance is world-space units.
- Returns the closest nonnegative intersection; rays starting inside return the exit hit.
- Parallel axes outside a box slab miss; grazing edges are accepted by this math helper.
- These semantics are unit-tested but **not asserted to match Minecraft's block selection behavior**.

## Evidence ledger
| Date | Version | Subject | Result | Confidence |
|---|---|---|---|---|
| 2026-11-20 | Target 26.3 (not yet runtime-verified) | Coordinate conventions | Independent unit tests added; vanilla reference observation pending | Hypothesis |
| 2026-11-20 | Target 26.3 (not yet runtime-verified) | Ray/AABB math | Geometry tests pass locally in design; vanilla reach/selection semantics untested | Implementation test |

## World storage foundation — 2026-11-20
- Implemented independent event-driven world state in `src/world.rs`.
- Chunk load/unload and block changes are explicit events; unloaded chunks are distinguishable from loaded chunks' default state.
- Block state IDs are opaque; no assumption that ID 0 means air.
- Sparse overrides are stored by section Y and local index. The internal section index layout is Y-major/Z/X and is only a storage choice, not a vanilla serialization claim.
- Tests cover negative chunk boundaries, loaded/unloaded distinction, overrides/default reset, and unload/reload.
- Reference parity: **not yet validated against Minecraft**. This is an architecture/storage foundation, not verified vanilla behavior.
