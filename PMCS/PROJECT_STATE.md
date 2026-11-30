# Project State

Updated: 2026-11-30

## Active project

Weft Engine: Android-first evolution of upstream Weft into a general-purpose 2D/3D Rust engine.

## Source of truth

- Active branch: `main`
- Archived previous project: `archive/old-mc-engine-2026-11-30`
- Upstream: https://github.com/Weft-Rust/Weft
- Pinned upstream baseline: `a263e71763d2de7fe2fc7d650b4e548ae212d164` (`master`, checked 2026-11-30)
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
- Active branch has been reset to a clean project scaffold.
- Upstream Weft has been audited at a high level. It is a voxel-oriented game engine, not yet a universal 2D/3D engine.
- Upstream code has NOT yet been imported into this clean working tree.
- No successful Android APK build or device test is claimed.

## Safety rules for future work

1. Never delete or replace a subsystem without recording why and preserving a recoverable commit.
2. Keep upstream license headers/notices and track provenance for every imported component.
3. Do not copy code from Horizon; Horizon is out of scope.
4. Do not claim build/test success without running it and recording evidence.
5. Keep PMCS updated with decisions, architecture changes, blockers, and test results.
