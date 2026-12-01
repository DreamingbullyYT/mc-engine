# Project State

Updated: 2026-12-01

## Active project

Weft Engine: Android-first evolution of upstream Weft toward a general-purpose 2D/3D Rust engine.

## Source of truth

- Active branch: `main`
- Archived previous project: `archive/old-mc-engine-2026-11-30`
- Upstream: https://github.com/Weft-Rust/Weft
- Pinned source commit: `a263e71763d2de7fe2fc7d650b4e548ae212d164`
- Upstream license: MPL-2.0

## User decisions

- Android is the primary platform.
- One application combines Weft Lab and Weft Editor.
- Use a hybrid strategy: retain useful upstream systems, selectively refactor or replace game-specific pieces.
- Long-term target: general-purpose engine supporting both 2D and 3D.
- Modding is a core capability; evaluate native Rust mods and safe sandboxed options separately.
- Local compilation on Android is a research requirement, not an assumed capability.
- Benchmark on the user's actual Android device against Godot only after equivalent workloads exist.
- Keep commits frequent and small; work on `main`.
- Explain Rust concepts and involve the user in implementation from beginner level.

## Current repository status

- Previous mc-engine state is preserved in the archive branch.
- Upstream source is imported as ordinary files under `engine/`; no Git submodule remains.
- Imported: upstream engine, Android, ABI, SDK, noise/render crates, Vulkan and wgpu backends, Cargo manifests/lockfile, WGSL shaders and font data.
- Intentionally excluded: `mods/base` game, test mods, examples, standalone app crate, game assets belonging to mods.
- Source pin is recorded in `engine/UPSTREAM.md`.
- The imported engine crate itself remains voxel/game-oriented in several systems; general-purpose 2D/3D refactoring is not yet done.
- No successful Android APK build or device test is claimed.

## Safety rules

1. Never delete or replace a subsystem without recording why and preserving a recoverable commit.
2. Keep upstream copyright and license notices and track provenance for imported files.
3. Do not copy code from Horizon; Horizon is out of scope.
4. Do not claim build/test success without running it and recording evidence.
5. Keep PMCS updated with decisions, architecture changes, blockers, and test results.

## Latest verified baseline (2026-12-01)

- Selected pinned upstream import compared against `a263e71763d2de7fe2fc7d650b4e548ae212d164`: 433/433 selected workspace files and 228/228 engine asset files present.
- Linux x86_64 CI run #16 passed locked Cargo metadata, full workspace/all-target check, and `weft_render` library unit tests using Rust 1.100.1.
- Linux and Android arm64 workspace cross-checks both passed in Actions run #19. After adding `weft_android_shell`, run #23 (`46628318515`) also passed both Linux workspace checks/renderer tests and Android ARM64 workspace cross-check.
- Android verification is cross-compilation only; no APK build, install, launch, or physical-device Vulkan test has been performed.
- Windows/macOS remain untested. Dependency license verification remains open.
- See `PMCS/ROADMAP.md`, `PMCS/ENGINE_AUDIT.md`, and `PMCS/M2_ANDROID_SHELL.md` for evidence and limitations.
