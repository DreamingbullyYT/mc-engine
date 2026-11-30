# Upstream Provenance

## Weft source import

- Repository: https://github.com/Weft-Rust/Weft
- Source branch at import: `master`
- Pinned commit: `a263e71763d2de7fe2fc7d650b4e548ae212d164`
- License: MPL-2.0; original license text is retained at `engine/LICENSE`.
- Imported files are normal Git files under `engine/`, not a submodule.

## Included

- `crates/engine`
- `crates/android`
- `crates/abi`
- `crates/sdk`
- `crates/noise`
- `crates/render`
- `backends/vulkan`
- `backends/wgpu`
- Workspace manifests/lockfile, Rust source, WGSL shaders and font source data.

The workspace membership list was narrowed to those engine-related crates.

## Excluded

- `mods/base` and its game content/assets
- `mods/testkit`, `mods/testmod`
- `examples/`
- `crates/app` (standalone desktop game launcher)
- Root-level game documentation and unrelated packaging assets

## Architectural caveat

The upstream `crates/engine` crate is not fully generic: it includes voxel terrain, block/world systems, game-oriented client/server logic, and related systems. This is the selected engine codebase to refactor, not proof that all those systems are universal engine features.

## Import policy

- Preserve upstream copyright and license notices.
- Keep a source manifest mapping imported files to this upstream revision.
- Preserve original file-level licenses; do not relabel upstream MPL-covered files as LGPL.
- Audit third-party dependencies and bundled assets separately.
- Re-run upstream build/CI before architectural changes.

## Import completeness follow-up (2026-12-01)

The initial import manifest said the upstream font source data was included, but the first runner-backed build exposed that the default bitmap font descriptor and PNG atlas had been omitted. Both files have since been restored byte-for-byte from the pinned upstream commit listed above under `crates/engine/assets/fonts/`. The lockfile has also been regenerated for the narrowed workspace, removing lock entries belonging only to excluded app/mod packages.
