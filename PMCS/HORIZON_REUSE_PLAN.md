# Horizon reuse plan (audit 2026-11-21 against upstream main 4e25c24d; reading only, nothing built by the auditors)

Horizon is about 2M lines; its terrain path (horizon-client-render gfx) is GPU-driven, tied to shader packs, HDR and mod code and cannot be lifted whole.

## Done (src/vendor, tests pass locally: 109 passed, 2 ignored; fmt and clippy clean)
- horizon-assets: json.rs, blockstate.rs, blockstate/{bind,choice}.rs, blockstate_tests.rs
- horizon-core: random.rs and random/ (vanilla Legacy and Xoroshiro, positional, worldgen), text.rs (Java parseInt), java_character.rs
- Shim: vendor/jmath.rs uses f64::ln instead of Horizon's fdlibm `log`; only the Marsaglia gaussian uses it. NOT bit-exact; replace before relying on gaussian parity.
- Shim: `crate::position::BlockPos` mapped to our world::BlockPos (same fields); Cargo feature `rng-trace` declared empty.
- Our own model_json.rs (MCRE-derived) is still in place, not yet replaced.

## Next ports (horizon-assets, path crates/horizon-assets/src)
1. model.rs (583): needs the `Loader` enum (NeoForge/OBJ/mod loaders) cut, vanilla only. Then replace model_json.rs.
2. resolve.rs (905): parent inheritance and texture slots; cut obj.rs, model_loaders.rs, CIT.
3. bake.rs + bake/transform.rs (952): quads, rotation, uvlock, UV; cut OBJ branch.
4. Atlas: write a small packer ourselves (Horizon's atlas_sources.rs is coupled to the mod API).
Then, from horizon-client-render: camera.rs, gfx/frustum.rs, light.rs (2.9k, pure CPU), mesher (4.7k, strip mod/CTM/leaf-culling/tint hooks), biome.rs vanilla path, write a plain per-section pipeline (no arena/GPU culling) with a trimmed terrain.wgsl. Nothing in horizon-client-render targets Android; wgpu uses Vulkan.

## Keep ours (smaller or not found upstream)
block_registry.rs, raycast.rs/voxel_raycast.rs (no upstream equivalent found). Horizon's chunk.rs (1.4k), collision (about 1.3k) are more complete but pull heavy dependencies (horizon-threads, lz4, postcard); decide per need.

## Our own dedupe candidates (reviewed by reading only)
World::with_loaded_chunks test helper (~35 lines), shared identifier charset check (assets.rs vs block_registry.rs), shared ray normalisation (raycast vs voxel_raycast), is_sha1_hex helper, section_key vs section_local_y, Aabb array arithmetic, dead public items (parity.rs, Aabb::contains/size) need owner decision.

## Update 2026-11-22
Done: model.rs, resolve.rs, bake.rs, bake/transform.rs vendored with loaders cut (items 1-3 of 'Next ports'); model_json.rs and model_resolver.rs deleted. Next: atlas packer, then chunk_mesh.rs against bake output, then light, mesher, camera, frustum.
