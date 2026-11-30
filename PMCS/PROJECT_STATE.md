# PMCS — Project State

## Project
- Repository: https://github.com/DreamingbullyYT/mc-engine
- Implementation: Rust, from scratch; Android-first with desktop/CI validation.

## Current milestone
**M2 rendering prototype + M3 world/resource foundations, with an initial generic section-mesher prototype (not playable and not vanilla parity).** The desktop Vulkan UI boots into the original menu canvas. CI run `44741391989` on commit `4ed76b3a` passed Linux format, Clippy, tests, build and artifact upload, plus Android ARM64 compile-check. The older baseline had both platforms green on `78da7ce`. Generic AABB geometry, voxel DDA traversal, local multi-box collision shapes, and a generic swept-AABB movement resolver are implemented and tested. These are geometry foundations only: vanilla block-state mappings, obstacle collection, entity movement ordering and player behavior remain unverified.

## Project use
- Private personal-use project; the user does not intend to share or distribute it. Prioritize their own Android/Linux workflows rather than public release requirements. Third-party license and provenance checks remain mandatory before code reuse.

## Objective
Build a playable vanilla Minecraft Java Edition experience first. The custom modding API is deferred until vanilla is playable.

## Target baseline
Minecraft Java Edition 26.3 is proposed; version/runtime details still need confirming.

## Decisions
- Independent implementation; do not depend on Horizon or clone proprietary code/architecture.
- Keep code small while preserving correctness and behavior.
- Adopt the strongest independently verified design ideas from other Rust Minecraft engines, then modularize and optimize them in our own architecture; do not merge whole engines or copy code without license/provenance review.
- Reduce lines only where a clear, tested internal refactor removes duplication. Preserve existing public functions/signatures/contracts, hooks/events, callback order, state transitions, and observable behavior. Never minify or sacrifice readability for line count. See `ENGINE_INTEGRATION_STRATEGY.md` and ADR 0001.
- Modular subsystem boundaries; remain a modular monolith until splitting into crates brings measurable benefit.
- Study and reuse strong existing Rust implementations component-by-component; private reuse requires exact license/provenance review and notice preservation. Any public distribution requires a renewed license-compliance review. See `ENGINE_INTEGRATION_STRATEGY.md`.
- Avoid unnecessary dependencies and validate each milestone in CI.
- Use Mojang assets only through legitimate access; do not redistribute.
- Modding API deferred until vanilla engine playable.

## Verified
- Rust bootstrap, desktop lifecycle, platform boundary.
- CI run 44720472026 on commit `78da7ce9257fd6c1149be8ee74f2e1bdbb63128b`: Linux **success** (format, Clippy, tests, build), Android ARM64 **success** (compile check).
- Public foundations: AABB, world coordinates, event-driven sparse chunk world, named block registry, float parity comparison helper.
- Vulkan adapter/device, window surface/swapchain, and resizable texture-based UI rendering.
- Replaced cube demo presentation with a fullscreen Vulkan texture pipeline; the menu software canvas uploads RGBA and is sampled to present. Linux and Android ARM64 compile-check verified; real Vulkan window runtime still not tested.
- Ray/AABB math and voxel traversal: implemented with tests; vanilla reach/selection rules are not reference-validated yet.
- Generic collision shapes: empty/full/multi-box local shapes, world translation, overlap query, and tests are implemented; state mappings and vanilla collision behavior remain unverified.
- Fixture infrastructure added under `tests/fixtures/collision_shapes/`: v1 human-readable format plus synthetic empty/full-cube/bottom-slab/two-box geometry sanity vectors. Fixture-driven tests validate row parsing, box counts and exact coordinate data. **These are synthetic sanity fixtures, not Minecraft parity observations.** Provenance and format are documented in the fixture README.
- Generic swept-AABB resolver in `src/collision.rs`: resolves one axis at a time (Y, X, Z), clamps motion at supplied world-space obstacles, preserves free-axis motion, and reports per-axis collision. Five geometry tests cover floor, wall, diagonal slide, negative direction, and unobstructed motion.
- Generic world broadphase in `src/collision_world.rs`: scans only block cells overlapped by a query AABB, resolves each BlockStateId through a caller-provided shape mapping, emits intersecting world-space boxes, and reports unloaded cells or missing mappings explicitly. Tests cover negative coordinates, empty shapes, missing mappings, out-of-range queries, and exact chunk-boundary contact. It does not define vanilla block-state mappings or claim vanilla movement parity.
- Explicit `CollisionShapeRegistry` in `src/collision_shape_registry.rs` stores state-to-shape mappings, rejects duplicates, and differentiates an unregistered state from an explicitly empty shape. `collect_registered_obstacles` now connects it directly to broadphase. Registration now uses `HashMap::entry` for a single lookup while preserving duplicate-rejection semantics.
- Menu prototype includes an original pixel-font canvas, stylized landscape, title/buttons, hover, Options toggles, placeholder World/Multiplayer/Realms screens, mouse and keyboard (Up/Down/Enter/Escape), and Quit. No Mojang textures/font or external source code copied. World creation, multiplayer and realms are explicitly placeholders.\n- `src/assets.rs` provides validated namespaced IDs, overlay roots, safe canonical path resolution, launcher version `assetIndex` descriptor parsing, verified asset-index JSON parsing, hashed object lookup under `assets/objects/<prefix>/<sha1>`, SHA-1 + size verification, PNG decoding to RGBA (RGB/grayscale/alpha variants) with overflow-checked allocation, and an `ImageData::is_valid` integrity check. Tests cover IDs, overlays, descriptor parsing, index/object integrity, PNG decode and invalid input. The menu now accepts an optional decoded image and software-rasterizes it as a cover-scaled background, then darkens it for readability; the desktop app loads a PNG from `MC_ENGINE_MENU_BACKGROUND` and falls back to its procedural landscape if unset/unreadable/invalid. This is the first asset-to-client rendering integration; it is not yet loading official version indexes or resource packs automatically.
- CI uploads `target/debug/mc-engine` as `mc-engine-linux-debug` for 7 days; run `44741391989` confirmed upload success.
- Reference strengths and behavior-preserving optimization rules are documented in PMCS; no external engine source has been copied.

## Latest CI verification
- Latest menu CI run `44741391989` on `4ed76b3a`: Linux and Android ARM64 **success**; Linux debug artifact upload succeeded.
- Menu work initially exposed a missing parenthesis in a Quit test (`77e162d3bf8907abab11c232ed0aaa5521bc4835`) and rustfmt issues across menu/desktop/module declarations. Corrected using the CI rustfmt diffs in commits `c62be63f`, `1ec2787e`, `12b68194`, `6ef6e4c0`, `2e4cab6b`, and `d5fa2533`. Added keyboard focus navigation. Fixed WGSL vertex-index builtin annotation in `de00c30d`. CI then found a duplicate `Menu`/`Renderer` import, removed in `58f5c9ee`, and the Options-button test hitbox was corrected in `56528a32`. CI found additional prototype issues: Clippy rejected unnecessary parentheses and casts in layout/math/test code, and wgpu 30 expects optional pipeline bind-group layouts. Fixes committed in `31f11d22`, `f25bbf20`, and `066b700f`; these were resolved; latest CI run `44741391989` is green on both targets.
- Added bounds tests for negative and infinite collision-shape coordinates in commit `322d3f0dda5d69a0374ddb6c289420aa77447050`. CI exposed that `Aabb::new` rejects NaN at construction (panic), so the invalid shape-level NaN test was removed in `049e41faa558ad49ccbafd507e42d7c444827b2c`. Added dedicated constructor regression tests for NaN and reversed bounds in `3b8657519c8d7d31cf2cd123ae8fd0199606c7a3`.

- CI run `44738973072` on `6569b57` Linux tests failed: 55 passed, 1 failed because the NaN AABB test triggered `Aabb::new`'s constructor assertion. Removed the unreachable shape-level NaN test in `049e41faa558ad49ccbafd507e42d7c444827b2c`, then added explicit AABB constructor regression tests in `3b8657519c8d7d31cf2cd123ae8fd0199606c7a3`. CI pending on latest.
- Reference validation run `44738973192` on `6569b57`: **success** (official metadata/client validation).
- CI run `44735501065` on commit `c5b9c9f2acecea3df23f6cb42aa64fd2a3b7a4e2`: Linux **success** and Android ARM64 compile check **success**.
- Commit `dfa8e638731c079a8ea7d7872a3412884867cfd9`: Linux format check failed due solely to `rustfmt` import ordering in `collision_shape_registry.rs`; Android ARM64 compile check passed. Fixed in commit `4d4600b597ae76c9ee0fe6cfc3e3c6bd6b379402`. CI for `f21e7edb6d7364c9f23d2bc02f796304ba3c8c2f` passed formatting but was still running when fixture changes landed. CI for fixture commit `8408a21a44ccfef111598b0b618d6f1dc9593ec2` failed `cargo fmt --check` (only line wrapping in new fixture tests); fixed in `4544cdc833d76db82003ee387cf1c713dec75bec`. New CI is pending.
- Reference validation workflow run `44736991238` successfully downloaded and verified official Minecraft 26.3 metadata/client and inspected it. Asset download was skipped (optional); this is reference-validation infrastructure, not gameplay parity proof.

## Next
1. Verify newest CI for menu/rasterizer/Vulkan texture pipeline; fix any compiler, shader, lint, or test failures.
2. Run desktop Vulkan runtime smoke test and capture screenshot if available; confirm title menu renders and clicks work.
3. Implement menu/world boot flow and asset/resource loading next. Menu's current game/server actions are placeholders.
3. Capture actual Minecraft 26.3 collision-shape observations and build the fixture comparison runner.
4. Define loaded/unloaded chunk edge policy and validate it against reference behavior.
5. Integrate player movement only after axis order, step-height, border and unloaded-chunk behavior are validated.
6. Profile Android/Linux and remove duplicated code only when tests prove behavior unchanged.


## CI follow-up (2026-11-20)
- Run `44751617010` on commit `287d8b4`: Android ARM64 compile-check **passed**; Linux format **passed**, Clippy failed because Rust 1.100 flags `chunks_exact(3)` and `chunks_exact(2)` as `chunks_exact_to_as_chunks` under `-D warnings` in PNG RGB/GrayscaleAlpha conversion.
- Fixed conversion loops to use `slice::as_chunks::<3>().0` and `as_chunks::<2>().0` in commit `f5c392bbdbfe059460437f1fc12d60d541d221c6`. This is a behavior-preserving idiom change; next CI run must verify Linux lint/tests/build and Android compile again.
- Temporary rustfmt automation was removed; no persistent auto-format workflow was added.


## Resource-to-menu integration (2026-11-20)
- Added optional decoded-image menu rendering: nearest-neighbor cover scaling, centered crop, and darkening for UI contrast. Existing no-image draw path remains unchanged.
- Desktop can load a PNG path from the `MC_ENGINE_MENU_BACKGROUND` environment variable. Invalid/missing image data falls back to the generated background; no image is bundled or committed.
- Added tests for background rendering dimensions/darkening and invalid-image fallback. CI validation is running for the implementation commits; runtime screenshot remains outstanding.
- Usage (desktop): set `MC_ENGINE_MENU_BACKGROUND=/path/to/your/background.png` before starting the app. The image must be PNG and will be decoded at startup.


## Reuse-first strategy update (2026-11-20)
- User explicitly authorized shifting from scratch-only implementation to copying and adapting well-built components from existing repositories to accelerate progress.
- PMCS rules and integration strategy updated to allow audited private-use code reuse, provided the exact license permits it, required notices/attribution and provenance are retained, and source restrictions are respected.
- Work should move from research-only summaries to concrete integration: inspect exact source/commit/files, adapt only the smallest useful subsystem, keep our architecture modular, remove unnecessary code/dependencies safely, add tests, and run CI.
- Do not merge whole engines. No Mojang proprietary source/assets. No Horizon dependency. For future publication/distribution, re-review all licenses and obligations before release.
- Current provenance statement remains true: no third-party engine source has been imported into mc-engine yet; next integrations will be tracked explicitly in PMCS.


## Reuse-first audit and section storage milestone (2026-11-20)
- Audited PommeMC/Client at `b262c8a38b268214474b05f93cc702217afba502` (GPL-3.0): inspected chunk/section storage, mesher, mesh-source, and mesh scheduling. Key strengths include palette sections, dirty generations, stale-job incarnation checks, neighbor readiness, and clear mesher/resource-source boundary. No Pomme code imported yet due GPL implications for any future distribution.
- Audited mcre-engine/mcre at `25eea2355d51775278a5dec4492e33edcf82eb94` (MIT): inspected resource-pack loading, metadata, merge, model resolution/baking, and interning. No code imported yet; full crate dependency graph is too broad for a focused integration.
- Implemented adaptive sparse/dense storage in `src/world.rs`: sparse overrides through 512 non-default states; dense 4096-entry section after threshold; demotes at 512 or fewer and removes empty sections. Regression tests exercise promotion, dense reads, demotion, and reclamation. This is our own implementation, not vanilla palette format/parity.
- This milestone has since expanded to immutable section snapshots, Arc-backed dense data with copy-on-write, section generations, and tests for snapshot stability and dense iteration. Latest code commit at this PMCS update: `9ebdc1ef405573f0b0f281f5af0db76811704a56`; CI is pending.
- Prior reuse audit CI run `44760188039` had Android ARM64 compile success; Linux failed only rustfmt diffs in menu/background files from earlier commits. Those formatting diffs are being corrected in the follow-up commit.


## Mesh-job boundary groundwork (2026-11-20)
- `World::section_snapshot(chunk, section_y)` returns an immutable owned snapshot for any section of a loaded chunk, including implicit/default-only sections. Unloaded chunks return `None`.
- `BlockSectionSnapshot` exposes local/index reads and iteration of only non-default entries, while preserving sparse/dense representation. Dense snapshots share an `Arc` and writes use copy-on-write; sparse snapshots copy their map.
- Each section carries a change generation. Snapshots capture it so later mesh-result acceptance can reject stale results. This is inspired by PommeMC's mesh-job incarnation/generation approach but independently implemented; no Pomme source copied.
- Unit tests cover snapshot reads, bounds, implicit sections, sparse snapshot immutability, dense Arc sharing/COW, dense iteration, and generation updates.
- CI run `44761282645` on `860d2372` passed Linux format, lint, tests, build, artifact upload, and Android ARM64 compile-check. That green run predates snapshot/COW changes. Latest snapshot implementation validation is pending.


## Initial chunk-mesh prototype (2026-11-20)
- `src/chunk_mesh.rs` added as a generic full-opaque-cube mesher using `BlockSectionSnapshot` inputs and optional six-face neighbor snapshots. Output is local integer vertices, face tags, and indices.
- It culls internal faces, retains boundaries when neighbor data is unavailable, and supports default-solid sections as well as sparse overrides.
- Synthetic tests cover isolated cube, adjacent cubes, boundary neighbor culling, and a solid default section. This is a geometry prototype only: no model JSON, texture UVs, atlas, lighting/AO, transparency, fluids, partial block shapes, GPU upload, or Minecraft parity.
- Latest code commit at documentation time: `e0f6382d8558fe599b9488c440b08054ed99b2ec`. CI for the mesher changes is pending; earlier snapshot/COW milestone run `44762052072` passed Linux and Android ARM64 after retrying an Android NDK download that initially ended with premature EOF.


## Adapted model JSON schema (2026-11-20)
- `src/model_json.rs` added: adapted small schema subset from MCRE MIT `mcre_assets/src/models/block.rs`, upstream commit `25eea2355d51775278a5dec4492e33edcf82eb94`. MIT notice is stored in `THIRD_PARTY_LICENSES/mcre-assets-MIT.txt` and file header names provenance.
- Uses existing serde/std types, not MCRE's crate/dependency graph. Includes model fields, element/face metadata and texture-slot alias resolution with cycle/missing-slot detection.
- Tests added for JSON defaults, alias resolution and errors. CI for this addition is currently pending; the first attempt failed Rust formatting only, and test formatting was corrected in subsequent commits. No green test result is claimed until latest run completes.
- Still missing model-parent inheritance, blockstates, actual model geometry processing and GPU rendering.


## Model parser CI correction
- The parser's first format-clean Linux CI attempt then failed Clippy on `manual_contains` in texture-slot cycle detection. Changed to `Vec::contains`; latest code commit `ae85a7621118c2d528ac95dc1b00e3eb830697ec` is covered by CI run `44769788652` (Linux format, Clippy, tests, build and artifact upload all passed; Android ARM64 compile is still running).

## Horizon reuse (2026-11-21)
- Decision 0003: vendor Horizon code under src/vendor (LGPL-3.0-or-later; licence handling for distribution OPEN). First batch vendored: blockstate parsing/binding/choice, vanilla random streams, Java parseInt. Local: cargo test 109 passed, fmt and clippy clean; CI pending. See PMCS/HORIZON_REUSE_PLAN.md.


## Model parent resolver (2026-11-21)
- Added `src/model_resolver.rs` as a separate inheritance layer, leaving `model_json.rs`'s public parsed schema unchanged.
- Resolves namespaced and default-`minecraft` parent IDs through a caller-supplied JSON loader; merges parent textures with child overrides; inherits elements and ambient-occlusion unless the child explicitly provides them; explicit `elements: []` clears parent geometry.
- Detects parent cycles, missing models, and malformed model JSON; recognizes `minecraft:builtin/generated` and `minecraft:builtin/entity` as empty built-in parents.
- Added tests for texture/elements/AO inheritance, explicit empty elements, AO override, missing parent, cycle, and built-in parent handling. CI is required before calling this validated.

## Direction (2026-11-22, decision 0005)
The from-scratch engine on main is the product again. The Horizon fork lives on branch `horizon-fork` as an archive. Next: vendor Horizon model/resolve/bake (loaders cut), then light/mesher/camera pieces per HORIZON_REUSE_PLAN.md.
- 2026-11-22: fixed CI on main (rustfmt in model_resolver.rs, a test helper lifetime, and the builtin-parent test used `block/generated` instead of `builtin/generated`). Local: 114 passed, 2 ignored; fmt and clippy clean. NOTE: model_resolver.rs (parent inheritance, written 2026-11-21 by another session) overlaps Horizon's resolve.rs plan; decide whether to keep it or replace it with the vendored Horizon resolver.
- 2026-11-22: vendored Horizon model.rs, resolve.rs, bake.rs and bake/transform.rs (upstream 4e25c24d) under src/vendor, with all NeoForge loader code cut (composite, obj, registered loaders, `visibility`, obj/mtl parsing; only `loader`/`visibility` fields and the matching blocks were removed, vanilla logic untouched). Our own model_json.rs and model_resolver.rs (389 lines) were deleted as duplicates; nothing else used them. Local: 118 passed, 2 ignored; fmt and clippy clean. Older mentions of model_json/model_resolver in this file and ROADMAP/REFERENCE_PROJECT_AUDIT.md describe the removed modules.
- Still not ported: texture atlas packer (ours to write), light, mesher, camera, frustum (see HORIZON_REUSE_PLAN.md).
- 2026-11-22: vendored Horizon's vanilla `Stitcher` port (src/vendor/stitch.rs, 178 lines, pub(super) changed to pub; atlas layout for square sprites, padding and mip rules as in vanilla, its 2 tests pass). It replaces the planned own atlas packer. Callers must pass sprite sides in vanilla's order (ties break by input index). Gap: no glue yet from baked quads (unit-atlas UVs) to atlas holder offsets; no test against real vanilla assets (none available here).
- 2026-11-22 (decision 0006 below): the mod-free Horizon crates are now workspace members, unmodified: crates/horizon-core (32k lines), horizon-assets (13k), horizon-world (223k: blocks, registry, NBT, regions, chunks, worldgen), horizon-threads (9k), horizon-guest-stack (0.2k); mc-engine depends on core, assets, world. This replaces the per-file copies under src/vendor (deleted; nothing used them). src/stitch.rs stays (from client-render). CI: fmt/clippy only for mc-engine (clippy --no-deps), tests for the whole workspace except horizon-guest-stack (its test reads sibling sources and fails here); local run: about 1,300 tests pass, 8+24+5 ignored. Linux check ~45 s; Android check pending in CI.
- Consequence: the NeoForge loaders cut earlier are back inside horizon-assets (unmodified crate, zero divergence). Our own world.rs, block_registry.rs, collision*.rs, raycast*.rs and assets.rs now duplicate horizon-world/assets and are to be replaced step by step.
- 2026-11-22: Android check failed after adding the Horizon crates: horizon-threads builds libmimalloc-sys (C) and the `cc` crate found no aarch64-linux-android clang. CI now exports CC/CXX/AR for the target. Result pending.
- 2026-11-22: deleted 12 own modules that nothing in the binary used and that Horizon crates already cover (aabb, block_registry, chunk_mesh, collision, collision_shape, collision_shape_registry, collision_world, parity, raycast, voxel_raycast, world, world_coords; about 2,400 lines). Horizon equivalents: horizon-world registry/chunk/collision, world_ray.rs (`clip_world`, `clip_with_interaction`), horizon-core geometry. Own code is now 1,661 lines (menu 726, assets 441, renderer 290, stitch 174). Local: 20 own tests pass. Statements above that describe those modules (earlier sections of this file, ROADMAP, REFERENCE_PROJECT_AUDIT) describe code that no longer exists.
- 2026-11-22: mc-engine is now a lib (`mc_engine`, crate-type cdylib+rlib) plus a thin bin. src/platform/app.rs holds the shared winit app (title menu; touch events act as pointer move and click); desktop `run()` builds the loop, Android `android_main(AndroidApp)` builds it with `with_android_app`. The cdylib is what RustDeck's loader would load (D-016): it exports android_main; RustDeck's NativeActivity glue expects `ANativeActivity_onCreate`, which winit's android-activity (native-activity feature) provides via the same crate. Unverified: Android build in CI, linking as a .so, running on a phone.
- 2026-11-22: assets.rs (441 lines: ResourceId, asset index, AssetManager, ImageData) replaced by image.rs (ImageData + PNG decode only, 100 lines with tests); the rest was unused and Horizon's horizon-assets covers resource reading. serde, serde_json and sha1 removed from our dependencies. Own code: about 1,490 lines (menu 726, renderer 290, stitch 174, image ~100, platform).
- 2026-11-22: added crates/horizon-light (branch port-light), Horizon's vanilla light engine from horizon-client-render at 4e25c24d: light.rs (2,932 lines, upstream 2,931 plus header; logic unchanged), chunk.rs (664 lines, trimmed from 1,435), blocks.rs (18, only the StateFacts fields light reads), lib.rs (15; `spans::time` is a plain closure call). Cut from chunk.rs: LevelShape(s), block entities, saved extras/mod attachments, structure starts, loot, census, heightmap-unrelated helpers. `dynamic_light`/`dynamic_emission` stay (plain data, no mod_api type). Local: cargo check -p horizon-light, cargo check --workspace and fmt/clippy for mc-engine pass; cargo test -p horizon-light 21 passed, 5 ignored (benchmarks/daily), 0 failed (all 26 upstream tests kept). Clippy on horizon-light itself fails only inside unmodified horizon-core (unknown lint `chunks_exact_to_as_chunks` on the local toolchain).
- 2026-11-22 mesher finding (agent audit, not built): Horizon's mesher (mesher.rs 3,030 lines + sides 824, lighting 589, packed 423, fluid 850) cannot be lifted alone. MeshTables/MeshCtx take the client-wide `Assets`/`RenderAssets` (sprite layers, animations, model_catalog, CTM `connected`, `fusion`, mod pipelines, PBR); baked faces come from models/catalog.rs (1,004 lines, needs sprites, packs, resource_source); tint needs biome.rs (1,331), environment::Colormap (1,588, polytone) and fluid_models (499); about 105 mesher.rs lines are threaded through shader-pack/CTM/leaf-culling/mod-tint switches, and cutting shader-pack format changes fluid/packed output. Estimated 5-6k extra lines plus edits inside mesher core.
- Decision for the next step: write our own small mesher glue (culling by registry facts, quads from horizon-assets bake, tint from a vanilla colormap) and copy only the pure formulas from Horizon (lighting.rs smooth light/AO, packed vertex packing, biome colormap sampling) with their tests, instead of porting the tangled core. Fall back to the full port (catalog + biome as their own crate first) only if parity tests against vanilla data need it.
- 2026-11-23: src/mesh.rs (~90 lines) added: `Blocks` trait (state, baked quads, FaceVisibility-style `visible`), vanilla culling via ModelQuad.cull, vanilla directional shade, `mesh()` over a cube. Not yet done: smooth light/AO (copy from Horizon lighting.rs), biome tint, fluids, atlas UV placement, GPU upload.


---

## Current authoritative direction — Weft Engine pivot (2026-11-30)

The user has accepted an Android-first hybrid general-purpose engine direction:
- Platform: Android.
- Application: one app containing Weft Lab and Weft Editor.
- Strategy: preserve useful mc-engine foundations, selectively adapt Weft components, replace voxel/game-specific limitations.

This supersedes the earlier Minecraft-Java-26.3-first objective and the previous decision to defer modding until vanilla parity. Earlier Minecraft parity, asset, world and collision work remains historical/reusable test material, but is no longer the engine's sole completion gate.

Current audit findings:
- Weft is a promising voxel engine and modding reference, not a universal engine. Its base game is a public-SDK mod, but its engine still contains voxel-specific world, client, server, rendering and physics systems.
- Weft offers a backend-neutral low-level renderer, Vulkan/wgpu backends, native Rust mod ABI/SDK and Android APK packaging.
- Weft's voxel chunk world, block collision and top-down camera are not general-purpose 2D/3D systems.
- mc-engine already has winit Android NativeActivity bootstrap, wgpu/Vulkan presentation, asset/resource foundations, geometry tests and Android ARM64 compile CI.
- The current Android workflow builds/uploads libmc_engine.so; it does not yet produce an installable APK. Physical Android validation is not evidenced.
- The current renderer is a software menu canvas uploaded through wgpu, not a general 2D/3D scene renderer.
- Root package license metadata (UNLICENSED) conflicts with workspace metadata (LGPL-3.0-or-later). Resolve before reuse/distribution.
- Existing horizon-* crates require renewed provenance/license audit.

No Weft source has been copied. See WEFT_AUDIT.md, ARCHITECTURE.md, ROADMAP.md and DECISIONS.md for the accepted direction and next gates.
