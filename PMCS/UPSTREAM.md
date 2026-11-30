# Upstream Provenance

## Weft

- Repository: https://github.com/Weft-Rust/Weft
- Source branch: `master`
- Pinned commit at project reset (2026-11-30): `a263e71763d2de7fe2fc7d650b4e548ae212d164`
- License: Mozilla Public License 2.0 (MPL-2.0); see root `LICENSE`.

The pinned revision's recursive Git tree contains 1,416 files (about 16.75 MB by GitHub-reported blob sizes). The source is not yet imported into this repository. Do not treat this metadata-only pin as a vendored source tree.

## High-level audit notes

Weft includes Vulkan and wgpu backends, an engine crate, ABI/SDK crates, native mod loading, an Android packaging path, and a voxel-oriented base game. The base game's voxel assumptions mean this is a foundation to adapt, not a finished universal 2D/3D engine.

## Import requirements

- Preserve upstream copyright and license notices.
- Keep a source manifest mapping imported files to upstream revision.
- Preserve original file-level licenses; do not relabel upstream MPL-covered files as LGPL.
- Audit third-party dependencies and bundled assets separately.
- Re-run upstream CI/build before architectural changes.
