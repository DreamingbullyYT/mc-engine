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

## Optimization and code-size policy (user requirement — binding)
The user explicitly requires us to learn from the strongest ideas in other Rust Minecraft engines, then independently modularize, optimize, and reduce code size wherever this can be done safely.

1. Preserve behavior first: do not change public function signatures, existing function contracts, hooks/events, callback order, state transitions, data formats, or externally observable behavior merely to shorten code.
2. Prefer small internal refactors: remove duplicated logic, share private helpers, simplify repeated branches, avoid unnecessary allocations/dependencies, and keep subsystem interfaces narrow.
3. Never minify, compress formatting, or sacrifice readability/tests to reduce line count. A shorter implementation is only better when it remains clear, maintainable, and equivalent.
4. Treat API/hook compatibility as a hard constraint. Any intentional contract change requires a separately documented decision and explicit user approval.
5. Establish baseline tests before refactoring; keep or add regression/parity tests and compare behavior before/after. If equivalence is uncertain, do not perform the refactor.
6. Profile before performance changes. Record device/CPU/GPU/RAM, build, scenario, and measurements; prioritize Android ARM64 constraints without degrading desktop/Linux validation.
7. Evaluate each borrowed idea independently; combine complementary strengths behind our own small interfaces instead of importing whole engines or their dependency stacks.
8. Track both outcomes: code-size/complexity change (where measurable) and runtime/memory effect. Do not claim an optimization based only on fewer lines.

## Reference strengths to translate into our own architecture
- Oxidecraft: clear client/game/world/assets/protocol separation, milestone discipline, and parity/difference tracking.
- MCRS: modular ECS/world/protocol/NBT organization; evaluate only boundaries that reduce coupling in our vanilla client.
- SteelMC: world/chunk simulation, lighting and parallel processing concepts; measure whether each fits our target version and client.
- NEWorld: systematic parity/regression testing and reproducible behavior comparisons.
- Minerust: GPU-driven rendering, visibility/culling, indirect submission, and asynchronous chunk/mesh streaming.
- PommeMC/Client: modern Java-version scope, Vulkan/client rendering, Android build work, and scripted vanilla comparisons.
- mcre-engine: explicit world events, authoritative mutable world with read-only consumers, and focused modules/crates.
- Hyperion: deterministic differential traces, simulation, collision/raycast and world-system design; server-only context must not be mistaken for client behavior.
- RustCraftMC/RustCraft-Public: backend-neutral Vulkan/D3D12 renderer concepts, GPU-local buffers, staging uploads and batching; license restrictions mean concepts only.
- RustMC: possible 26.3 reference target, but its Horizon-fork lineage means it is not an independent architecture validation source and must not pull this project toward Horizon dependencies.

These are research directions, not implementation claims. Validate repository identity, fork lineage, target version, exact feature evidence, and license before relying on a candidate.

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

## Private-project scope
The user confirms this repository is a private, personal-use project and does not intend to share or distribute the engine. This affects our engineering priorities: optimize for the user's own Android/Linux devices and workflows, not packaging, public release, or third-party support.

This does **not** mean license conditions can be ignored. Before copying or adapting third-party code, still identify the exact source files, commit, license, notices, and any use restrictions. In particular, do not assume a noncommercial/source-available license automatically permits every form of private use, and do not misrepresent code provenance. Keep a record of all reused material even while the project remains private.

## Required optimization workflow
For each subsystem, compare the strongest relevant reference approaches, then:
1. Extract the useful behavior/algorithm and its evidence; distinguish client behavior from server-only designs.
2. Define the smallest clean module boundary that preserves all current contracts.
3. Identify duplicate work, allocations, branches, dependencies, and data copies.
4. Prefer one shared implementation over repeated equivalent logic when this does not alter hooks, event emission, callback ordering, error behavior, or state transitions.
5. Add tests for both the intended behavior and the compatibility constraints before simplifying.
6. Measure runtime and memory impact on Android ARM64 and Linux where practical.
7. Record what changed, what was preserved, test results, and any unresolved parity gaps in PMCS.

The target is the smallest maintainable implementation that provides the required behavior—not the fewest possible lines at any cost.
