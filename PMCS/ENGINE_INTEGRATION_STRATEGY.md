# Modular Engine Integration & Parity Strategy

## Goal
Build a modular Minecraft Java Edition engine targeting 26.3, Android-first, with vanilla observable behavior as the priority. We are no longer limited to independent reimplementation: selectively copy, adapt, and integrate proven components from existing Rust projects when this materially accelerates development and the exact license permits our intended private use. Keep attribution, notices, source/commit/file provenance, and license obligations intact. Prefer adaptation into our architecture over whole-engine merges.

## Integration policy
1. Never merge entire engines or import broad dependency stacks without a review.
2. For each candidate component, evaluate correctness evidence, performance, portability, maintainability, dependency cost, Android support, target-version fit, and license.
3. Keep components behind narrow internal interfaces so alternatives can be swapped and tested.
4. Reuse is allowed for this private, non-distributed project when the exact license, repository/commit, file provenance, and conditions for private use are understood. Preserve notices and track modifications. If distribution/publication ever becomes intended, perform a full compatibility review and choose/confirm the engine license before release. Do not treat private use as permission to violate license restrictions.
5. GPL/AGPL code can generally be used and modified privately, but distribution triggers license obligations; track these and avoid distribution unless compliance is deliberately handled. Source-available/noncommercial restrictions must be read precisely: reuse only if private use is expressly permitted; otherwise request permission or use concepts only.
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
\n\n## Strategy change — reuse-first (2026-11-20)\nThe user explicitly changed the approach: prioritize copying/adapting well-engineered existing components over building every subsystem from scratch. This is authorized for private personal use, subject to the exact license permitting that use, provenance/notice preservation, and avoiding restricted noncommercial/source-available terms that do not permit it. Favor focused modules, smallest useful dependency set, our architecture and tested behavior. No whole-engine merge. Any future publication/distribution requires renewed license compliance review. The next work is to audit candidate code and integrate one high-impact subsystem, not merely write research summaries.\n


## License-aware reuse decisions (2026-11-20)
- MIT sources such as mcre-engine/mcre are preferred for focused code reuse because they preserve a simpler future licensing path; retain required copyright/license notices for any imported code.
- GPL-3.0 sources such as PommeMC/Client are technically usable for this private modified project, but importing their code may require the combined derivative to be GPL when distributed. Do not import GPL code without recording the exact files/revision and license notices, and make the user aware of future distribution consequences.
- Current section-storage optimization is independently written. It is a provisional hybrid sparse/dense representation; no Pomme source has been copied.
- Every reused module must have a provenance entry: repository URL, exact commit, source file(s), SPDX/license, modifications, dependency changes, and tests validating behavior.


## Architecture pivot — Weft Engine (2026-11-30)

The user selected an Android-first, hybrid Weft Engine direction: one Android application with Weft Lab and Weft Editor; preserve useful mc-engine foundations; selectively adapt Weft; replace voxel/game-specific limitations to support general-purpose 2D and 3D games.

Weft audit outcome:
- Strong candidates: backend-neutral render interface, Vulkan/wgpu backend separation, versioned native mod ABI/SDK, base-game-as-mod pattern, mod registration/edit/replace hooks, diagnostics and Android APK packaging.
- Not general-purpose foundations: Weft's 16³ voxel chunk world, GPU terrain generation, voxel-specific client/server, block collision movement and top-down camera. These belong in an optional voxel module/sample.
- Native Rust libraries are not sandboxed. Treat them as trusted code; investigate WASM/script isolation for untrusted mods.
- Weft's Android build packages prebuilt ARM64 native libraries into an APK. This does not prove that Rust mods can be compiled on-device.

Target-repository audit outcome:
- Keep the existing winit Android NativeActivity bootstrap and wgpu/Vulkan path as the initial baseline.
- Keep asset/resource validation and generic geometry foundations after regression tests.
- Current CI builds an Android ARM64 shared library but does not produce an installable APK.
- Current renderer is a menu-canvas path, not a general 2D/3D scene renderer.
- The repository contains Horizon-derived crate names; audit exact provenance and license before retaining or adapting them.
- Root package UNLICENSED conflicts with workspace LGPL-3.0-or-later; resolve before code import or distribution.

No Weft source was copied as part of this pivot/audit. See WEFT_AUDIT.md, ARCHITECTURE.md and ROADMAP.md.
