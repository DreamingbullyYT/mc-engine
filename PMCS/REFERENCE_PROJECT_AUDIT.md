# Independent Rust Minecraft Reference Audit

Audit date: 2026-11-20. This is a preliminary repository-level audit, not a source-file reuse approval.

## Selected projects

### PommeMC/Client
- Repository: https://github.com/PommeMC/Client
- Independent upstream: repository metadata reports `fork=false`.
- Target scope stated by README: Java Edition 1.20 through 26.3.
- Client with Vulkan renderer, Android build work, chunk meshing/culling, resource packs, physics, and scripted in-game parity tests.
- License reported by GitHub metadata: GPL-3.0; README identifies GPL-3.0-or-later. Confirm exact LICENSE before any reuse.
- Candidate strengths: Vulkan rendering/culling, Android packaging/build, vanilla comparison tests, broad client feature architecture.
- Reuse gate: GPL family and our project license is currently UNLICENSED. Research-only pending license decision.

### mcre-engine/mcre
- Repository: https://github.com/mcre-engine/mcre
- Independent upstream: repository metadata reports `fork=false`.
- License reported by GitHub metadata and README: MIT.
- Workspace has focused crates including `mcre_core`, `mcre_world`, `mcre_assets`, `mcre_resource_pack`, filesystem and downloader crates.
- World-model docs describe one authoritative mutable World, explicit WorldEvents, read-only WorldView, and explicit chunk load/unload events. This pattern is useful for bug isolation and deterministic testing.
- Candidate strengths: crate/module boundaries, platform-agnostic core, explicit world mutations, resource pack abstractions.
- Reuse gate: inspect exact file license and attribution, dependency and behavior fit, and keep provenance record. No source copied so far.

### loofyser/Oxidecraft
- Repository: https://github.com/loofyser/Oxidecraft
- Independent upstream: repository metadata reports `fork=false`.
- Target begins with Java 1.8.9 / protocol 47.
- Workspace separates protocol, world, assets, renderer, game, launcher, and client. Repository documents milestones, parity/difference notes, and test scripts.
- License reported by GitHub metadata: GPL-3.0; README specifies GPL-3.0-only. Confirm LICENSE before reuse.
- Candidate strengths: incremental milestone discipline, subsystem separation, reference capture/parity workflow, world/assets/render/game separation.
- Reuse gate: GPL-3.0-only and project license unresolved; research-only pending license decision.

### hyperion-mc/hyperion
- Repository: https://github.com/hyperion-mc/hyperion
- Independent upstream: repository metadata reports `fork=false`.
- Description: server engine for massive custom events; it is not a vanilla client or Android renderer.
- License reported by GitHub metadata: Apache-2.0.
- Differential testing documentation describes recorded vanilla-server traces and deterministic JSON scenarios replayed in tests; it notes this has caught projectile-physics mismatches.
- Candidate strengths: differential test design, simulation, geometry, collision/raycast, server-side world behavior. Use only for subsystems applicable to a client engine.
- Reuse gate: inspect exact files and dependencies before any adoption; no source copied.

### RustCraftMC/RustCraft-Public
- Repository: https://github.com/RustCraftMC/RustCraft-Public
- Repository metadata reports `fork=false`, but README identifies it as a RustCraft 1.8.9 client. Its relationship to other similarly named projects must be checked before treating it as independent.
- README states Vulkan and Direct3D 12, backend-neutral renderer, GPU-local buffers, asynchronous staging uploads, chunk batching, and Lua scripting.
- GitHub metadata does not identify a standard license; README describes a noncommercial source-available license.
- Candidate strengths: renderer backend abstraction and GPU upload techniques, as concepts.
- Reuse gate: do not reuse code or distribute derivatives without explicit permission and full license review; research only.

## Research findings we should adopt as design principles
- One authoritative world state; rendering and other systems consume read-only views.
- Mutations are explicit events, so event order can be recorded/replayed and tested.
- Chunk load/unload are explicit; avoid hidden cache eviction inside world-state code.
- Each subsystem has its own tests and interface.
- Use deterministic recorded traces/reference fixtures for parity; differences are quantified and reported.
- Renderer consumes world snapshots/meshes and does not own or mutate gameplay state.
- Platform-specific code is isolated.

## Additional research leads from the user's comparison
These were discussed as useful architectural references, but are not yet audited to the same repository-metadata/file-level standard as the projects above. Treat them as leads, not verified implementation recommendations:

- MCRS — study modular ECS, world, protocol, and NBT boundaries. Exact upstream URL, identity, target scope, and license must be recorded before any code-level review.
- SteelMC — study chunk/world simulation, lighting, parallel processing, and singleplayer/server integration ideas. Confirm the exact repository and version scope first.
- NEWorld — study parity fixtures, regression testing, and reproducible comparisons. Confirm exact repository identity and license before any reuse.
- Minerust — study GPU-driven/indirect rendering, visibility culling, and asynchronous chunk/mesh streaming. Confirm exact repository identity, renderer scope, and license.
- RustMC — a possible Minecraft 26.3 reference, but discussed as a Horizon fork; do not count it as an independent project or use it to introduce Horizon coupling. Verify exact fork ancestry before citing behavior.
 
## Independence and reuse
A fork or derivative is not a separate independent source of ideas. RustCraftMC's repository and README indicate its lineage/relationship needs to be considered; don't count duplicate implementations as independent validation. Never use code from a project until exact source file, commit, license, copyright notice, and dependency obligations are recorded in a component decision entry.

## Audit status
- Repository identity, top-level architecture and license metadata reviewed for the projects above.
- Exact source files have not been reviewed for reuse.
- No code from these repositories has been copied into mc-engine.
- Our repository is still marked `UNLICENSED`; choose the intended project license before planning code imports or external distribution.


## Reuse-first focused source review (2026-11-20)

### MCRE resource-pack subsystem — audited candidate, not imported
- Repository: https://github.com/mcre-engine/mcre
- Reviewed commit: `25eea2355d51775278a5dec4492e33edcf82eb94`
- Exact MIT license text inspected; copyright notice is Dilshad (2025), and MIT notice must be retained for copied substantial portions.
- Inspected files: `crates/mcre_resource_pack/src/pack.rs`, `lib.rs`, `models.rs`, `blockstates.rs`, and `Cargo.toml`.
- Useful concepts/code: async platform-agnostic filesystem abstraction; layered packs; raw JSON caching; blockstate/model merge; pack filter handling.
- Caveats: subsystem depends on MCRE's filesystem, generated/static Minecraft data, world/assets model and multiple crates. Its pack/model loader does not align directly with mc-engine's current minimal asset manager; some filter/merge behavior deserves test review. Do not import the entire crate or dependencies wholesale.
- Decision: candidate for selective MIT reuse after a narrower function-level review and interface design; no code copied yet.

### PommeMC/Client chunk mesher — high-priority candidate, not imported
- Repository: https://github.com/PommeMC/Client
- Reviewed commit: `b262c8a38b268214474b05f93cc702217afba502`
- Exact LICENSE inspected: GPL-3.0; client manifest says GPL-3.0-or-later. Private use/modification is permitted; any distribution of a covered derivative requires GPL compliance, including source and license obligations. Preserve copyright/license and mark changes if ever distributed.
- Repository description and README target vanilla server compatibility across Java 1.20–26.3, making it more version-relevant than older 1.8.9 clients.
- Inspected `pomme-client/src/renderer/chunk/mesher.rs`, `pomme-client/src/renderer/chunk/mod.rs`, `pomme-client/src/world/chunk.rs`, and `pomme-client/Cargo.toml`.
- Strengths: packed terrain vertex layout, section-level meshes and bounds, separate opaque/cutout/translucent index ranges, visibility/culling, worker scheduling and stale-upload protection.
- Caveats: code is tightly integrated with PommeMC's world/block/render assets, azalea types, shaderpack support, and extensive dependencies. Importing the whole renderer would be too costly and coupling-heavy.
- Decision: extract/adapt a focused section-mesh/vertex-packing design (and selected exact code if useful) once mc-engine's chunk/section data and render interface are defined. Track provenance and retain GPL notices. No source copied yet.

### Provenance update
As of this review, no external engine source has been copied into mc-engine. These are concrete audited reuse candidates; the next integration work should proceed from source-level adaptation rather than scratch-only implementation.


## Reuse-first source audit — chunk storage / resource loading (2026-11-20)

### PommeMC/Client
- Repository: https://github.com/PommeMC/Client
- Audited revision: `b262c8a38b268214474b05f93cc702217afba502` (master at audit time).
- License reported by GitHub: GPL-3.0. License file present.
- Relevant modules inspected: `pomme-client/src/world/chunk.rs`, `pomme-client/src/renderer/chunk/mesher.rs`, `mesh_source.rs`, `mesh_columns.rs`.
- Strengths: palette-based section storage, explicit chunk/section ownership, meshing jobs separated from mesh-source/resource assets, generation/incarnation tracking for stale jobs, dirty section tracking and neighbor gating.
- Reuse decision: no source code imported in this milestone. GPL code may be privately modified for this private project, but importing it would impose GPL obligations on any future distribution of a combined derivative. Avoid direct copying until the user explicitly chooses a GPL-compatible release policy; independently implement small components or keep the project private and preserve a full provenance/notice record if exact code is later imported.

### mcre-engine/mcre
- Repository: https://github.com/mcre-engine/mcre
- Audited revision: `25eea2355d51775278a5dec4492e33edcf82eb94` (main at audit time).
- License reported by GitHub: MIT; repository contains LICENSE.
- Inspected resource-pack modules: `mcre_resource_pack/src/pack_meta.rs`, `pack.rs`, `blockstates.rs`, `models.rs`, `resolve.rs`, `lookup.rs`; filesystem path abstraction and assets IDs.
- Strengths: clear load/merge/resolve/bake stages, platform-neutral filesystem interface, typed asset IDs, model-parent resolution, interned texture strings.
- Reuse decision: valuable candidate for resource-pack/model pipeline. No source copied yet; current engine has no resource-pack format/model pipeline, and importing the entire crate would pull a large dependency graph and Minecraft-version data assumptions. Next audit should identify the smallest MIT-licensed, dependency-light module to adapt once the client has chunk mesh input contracts.

### Current implementation change: adaptive section storage
- Added sparse/dense section storage in `src/world.rs`: sparse HashMap for up to 512 non-default states; promotes to a contiguous 4096-entry section when occupancy exceeds 512; demotes when occupancy falls back to 512 or fewer; empty sections are removed.
- This is an independently implemented hybrid design, not copied from either reference. It borrows the general performance goal of compact section storage, but is **not vanilla paletted-container parity** and does not use Minecraft's bit-packed palette format.
- Regression tests cover promotion, reads through dense storage, demotion, default-state restoration, and empty-section reclamation.
- Added immutable `BlockSectionSnapshot` for mesher workers: local/index reads, default-state access, non-default iteration, and section generation. Sparse snapshots clone the small map; dense snapshots share `Arc<[BlockStateId; 4096]>` and world writes use copy-on-write. This lets a mesh worker retain a stable snapshot without blocking world mutation.
- Section generations increment only for changed block states and are captured by snapshots, allowing stale mesh results to be detected by comparing generations. Generation wraps at `u64::MAX`.
- Dense snapshot tests verify shared Arc before mutation, COW after mutation, immutable old data, and enumeration counts. This remains an internal storage/snapshot design, not vanilla parity.
- Rationale: keep low-occupancy edit workloads sparse while providing contiguous, predictable reads for denser sections. The threshold is provisional and requires profiling before claiming performance improvement.


## Initial full-cube section mesher (2026-11-20)
- Added `src/chunk_mesh.rs`, a generic prototype producing local integer-position vertices and indices for states classified by a caller as full opaque cubes.
- It culls shared faces between adjacent full cubes, samples six optional section neighbors at section edges, and treats unavailable neighbor sections as open/visible.
- Tests cover isolated cube (6 faces), adjacent pair (10 faces), boundary face culling when neighbor data is supplied, and a default-solid 16³ section (only 1536 outer quads).
- This is not copied from PommeMC or MCRE. It is a small independently implemented baseline using the previously added snapshots; no block models, atlas UVs, lighting/AO, fluids, cutout/transparency, partial shapes, render upload, or vanilla parity are claimed. The Pomme mesher remains an audited reference, not imported source.


## First adapted third-party code (2026-11-20)
- The project now contains an adapted subset of the block-model JSON schema in `src/model_json.rs`, based on MCRE's MIT-licensed `crates/mcre_assets/src/models/block.rs` at commit `25eea2355d51775278a5dec4492e33edcf82eb94`.
- Adapted types cover model parent ID, ambient occlusion, texture slots, element bounds, element rotation fields, face texture/UV/rotation/cullface/tint, and shade defaults. The code uses our existing `serde` and standard collections rather than MCRE's `mcre_core`, alloc wrappers, and custom hash-map types.
- Added our own texture-slot alias resolver with missing-slot and cycle errors, plus parser/alias regression tests. No MCRE renderer, geometry generation, or runtime crate was imported.
- The upstream MIT license text is retained at `THIRD_PARTY_LICENSES/mcre-assets-MIT.txt`; the adapted file includes a provenance header. This is a deliberate small code adaptation, not merely inspiration.
- Limitations: parent-model inheritance, blockstate variant/multipart selection, model rotations/geometry processing, UV generation, texture-atlas integration, and vanilla parity are not implemented yet. The schema currently supports only the listed subset.
