# Weft Engine — Android-first fork and evolution

This repository is the active development line for an Android-first, general-purpose Rust game engine built by adapting the upstream [Weft](https://github.com/Weft-Rust/Weft) engine.

We are starting from upstream Weft rather than continuing the previous Minecraft-specific prototype. The previous project is preserved in the branch `archive/old-mc-engine-2026-11-30`.

## Direction

- Android is the primary development and testing platform.
- One Android application will contain **Weft Lab** (runtime/build/test tools) and **Weft Editor** (project and scene editing).
- Keep useful upstream systems; refactor game-specific assumptions behind optional modules.
- Evolve toward general-purpose 2D and 3D projects, with a scene/component model, renderers, physics, assets, and modding.
- Preserve frequent, small commits and keep project decisions in `PMCS/`.
- Learn Rust alongside development: beginner-friendly explanations, small tasks, and gradually increasing ownership of implementation.

## Upstream baseline

- Repository: https://github.com/Weft-Rust/Weft
- Branch: `master`
- Pinned starting commit: `a263e71763d2de7fe2fc7d650b4e548ae212d164`
- Upstream license: MPL-2.0. See `LICENSE` and preserve upstream notices in reused/modified files.

## Current status

The previous `mc-engine` working tree has been reset after being preserved on the archive branch. The upstream code import and Android adaptation are the next implementation steps; this repository must not be considered buildable until those steps and CI validation are complete.

See [PMCS/PROJECT_STATE.md](PMCS/PROJECT_STATE.md), [PMCS/ARCHITECTURE.md](PMCS/ARCHITECTURE.md), [PMCS/ROADMAP.md](PMCS/ROADMAP.md), and [PMCS/LEARNING_RUST.md](PMCS/LEARNING_RUST.md).
