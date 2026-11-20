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
