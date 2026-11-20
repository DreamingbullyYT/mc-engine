# Modular Engine Integration & Parity Strategy

## Goal
Build an independent, modular Minecraft Java Edition engine targeting 26.3, Android-first, with vanilla observable behavior as the priority. Study independent Rust projects and selectively reuse code only after license and provenance checks; otherwise independently implement the ideas.

## Integration policy
1. Never merge entire engines or import broad dependency stacks without a review.
2. For each candidate component, evaluate correctness evidence, performance, portability, maintainability, dependency cost, Android support, target-version fit, and license.
3. Keep components behind narrow internal interfaces so alternatives can be swapped and tested.
4. Reuse is allowed only when the component's exact license and provenance are known, compatible with our project's eventual distribution/license, and required notices are preserved. No code is imported while our own repository license remains unresolved.
5. GPL/AGPL components may impose obligations on combined/distributed works. Treat them as research-only until a project-license decision and legal review. Do not take code from source-available/noncommercial projects for distribution.
6. Do not use Mojang-owned source, assets, binaries, or proprietary code as committed materials. Runtime assets must be obtained by the user through legitimate sources.

## Architecture approach
Start as a modular monolith in the existing Rust package. Split into workspace crates only when there is a concrete benefit for build isolation, platform separation, tests, or dependency control.

Planned boundaries:
- core: time/tick, math, error types, events
- platform: Android/Linux lifecycle, input, filesystem, clock
- assets: resource identifiers, packs, decoding, cache
- world: block definitions/states, chunks, sections, dimensions
- simulation: deterministic tick and world/entity updates
- physics: collision shapes, movement resolution, raycast
- player: controls, camera, interaction
- renderer: Vulkan resources, mesh upload, passes, culling
- networking: protocol, packet serialization, connection
- client: menus, HUD, inventory, state flow
- parity: fixtures, reference observations, regression tests

Dependency direction: core and game data must not depend on platform APIs or renderer. Renderer consumes snapshots/meshes and must not mutate gameplay. Platform adapts OS facilities to engine interfaces.

## Candidate research registry (not an endorsement; re-audit before reuse)
| Project | Potential strengths to study | Target fit | License/reuse status |
|---|---|---|---|
| PommeMC/Client | Vulkan rendering, chunk mesh/culling, Android work, vanilla test workflows | 1.20–26.3 | GPL-3.0-or-later reported; research-only until license decision |
| mcre-engine/mcre | Modular client structure, platform abstraction, shader/resource-pack direction | Client, version scope to verify | MIT reported; file-level notices/provenance audit required |
| loofyser/Oxidecraft | Milestones, subsystem decomposition, client/game/world/assets separation, tests | 1.8.9 initially | GPL-3.0-only reported; research-only until license decision |
| RustCraftMC/RustCraft-Public | Vulkan/D3D12 renderer/backend separation, GPU upload/batching | 1.8.9 | Noncommercial source-available license; no code reuse for distributed engine |
| Hyperion | Server-side world systems, collision, raycast, lighting, ECS ideas | Server, version scope to verify | License and exact repo scope to audit |
| SteelMC | Server world simulation and singleplayer integration ideas | Server-side | License and repository relationship to audit |
| Other independent Rust voxel projects | Meshing, storage, GPU scheduling, profiling techniques | Varies | Add only after identity, fork status, license, and code evidence verified |

Forks are not independent inspiration sources; identify upstream ancestry and avoid counting duplicated implementations as separate evidence.

## Component evaluation record
Every candidate component gets a record:
- source repository, commit/tag, exact file(s)
- license and copyright notices
- upstream/fork relationship
- intended subsystem and interface
- version/behavior coverage
- benchmark/test evidence
- adaptations and dependency changes
- decision: reuse / adapt / independently implement / reject
- parity and regression tests

## Parity and bug isolation
For each behavior:
1. Record Minecraft version, environment, inputs, and expected observable outputs.
2. Keep reference observations and confidence (verified / partially verified / hypothesis).
3. Add deterministic unit tests for math and state logic.
4. Add fixture/reference tests where outputs can be captured safely and legitimately.
5. Add regression tests for every fixed bug.
6. Run subsystem tests, then full CI.
7. Avoid claiming 1:1 parity without reproducible evidence.

Parity test categories:
- coordinates/chunk boundaries and negative coordinates
- collision and movement
- raycast/targeting
- chunk/block state updates
- rendering screenshots and frame metrics (where deterministic)
- resource loading/pack precedence
- protocol packet behavior
- world save/load

## Optimization policy
Correctness and a reproducible baseline first. Optimize based on profiling. Preserve parity tests and functionality. Record CPU/GPU/RAM measurements, device, build, and scenario. Android budgets are first-class; avoid unbounded caches and unnecessary allocations.

## Immediate sequence
1. Stabilize current CI (format/lint/test/build, Android ARM64).
2. Audit repository license policy and candidate licenses before code reuse.
3. Establish crate/module boundaries without prematurely splitting Cargo packages.
4. Add parity harness and evidence ledger.
5. Implement core world/block/chunk model with tests.
6. Implement physics and raycast after the reference fixtures are defined.
7. Continue renderer from the current Vulkan prototype, with renderer isolated from game state.

## Status
This is a strategy, not a claim that any candidate code has been integrated. Candidate descriptions and license labels are preliminary and must be verified against the exact repository revision and files before reuse.


## Research note — world model
The MCRE world-model document describes a single mutable owner, explicit WorldEvents, read-only observation, and chunk load/unload events. We implemented an independently designed minimal version of the event-driven state boundary in `src/world.rs`; no MCRE source was copied. This is a design reference only, and the current storage layout still needs performance and parity review.


## Registry foundation
Added a minimal named block registry with opaque runtime BlockId, default state mapping, duplicate/identifier validation, and tests. It is intentionally not a claim about vanilla's exact registry ordering or state IDs.


## Parity comparison helper
A small `src/parity.rs` utility compares floating-point observations with absolute/relative tolerance and rejects non-finite inputs or invalid tolerance. It is only a comparison primitive; verified reference fixtures and provenance are still required to claim parity.
