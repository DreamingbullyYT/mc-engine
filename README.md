# Weft Engine — Android-first fork and evolution

This repository is the active development line for an Android-first, general-purpose Rust game engine built by adapting upstream [Weft](https://github.com/Weft-Rust/Weft).

The previous project is preserved in branch `archive/old-mc-engine-2026-11-30`.

## Repository layout

- `engine/`: directly imported upstream engine workspace and selected engine crates.
- `PMCS/`: project architecture, decisions, roadmap and learning plan.
- No Git submodule is used.
- The upstream base game (`mods/base`), test mods, examples and standalone game app are intentionally not imported.

## Engine source baseline

- Upstream: https://github.com/Weft-Rust/Weft
- Pinned source commit: `a263e71763d2de7fe2fc7d650b4e548ae212d164`
- License: MPL-2.0; see `engine/LICENSE`.
- Imported directly as normal repository files under `engine/`.

The imported workspace contains the engine crate, Android entry crate, ABI, SDK, noise/render crates and Vulkan/wgpu backends. The selected upstream workspace also includes its engine-owned assets (fonts, textures, language data, sounds and animations). The base game mod, test mods, examples and standalone desktop app remain excluded.

## Important limitation

Upstream Weft's `weft_engine` crate itself still contains voxel-game-oriented systems (world, terrain, block registry, client/server gameplay, etc.). Excluding `mods/base` does not magically make that crate a finished universal engine. The next work is to audit dependencies, build the imported baseline, then isolate voxel-specific systems behind optional modules while adding general 2D/3D scene APIs.

## Direction

- Android-first.
- One app combines **Weft Lab** and **Weft Editor**.
- Hybrid strategy: preserve useful upstream systems and selectively refactor game-specific assumptions.
- General-purpose 2D and 3D target.
- Modding is a core capability; native Rust mods are trusted code unless sandboxed.
- Prove local Rust compilation on Android with a small experiment; do not assume it works.
- Learn Rust alongside development through small practical exercises.

See `PMCS/` for the authoritative project plan.
