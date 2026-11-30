# Weft Engine

Android-first, general-purpose game engine in Rust, developed in this repository (mc-engine).

The project is pivoting from a Minecraft-Java-first prototype to a hybrid engine architecture: preserve the useful foundations already in this repository, selectively adapt proven ideas from Weft, and replace voxel/game-specific constraints where they prevent general-purpose 2D and 3D games.

## Product direction

- One Android application with two modes: **Weft Lab** for interactive engine tests and diagnostics, and **Weft Editor** for creating and editing projects.
- A general-purpose core for lifecycle, resources, scheduling, input, diagnostics and rendering.
- Separate 2D and 3D rendering paths on shared GPU infrastructure.
- A scene/composition model suitable for a visual editor.
- Independent 2D, 3D and voxel physics/world modules.
- Extensible Rust modding API, local mod build workflow, and a sandboxed option for untrusted extensions.
- Android ARM64 is the primary runtime target; desktop builds remain useful for CI and development.
- Performance claims against Godot must be backed by reproducible, same-device benchmarks.

A Minecraft-like voxel game may remain a sample or validation workload, but vanilla Minecraft parity is no longer the engine's primary completion gate.

## Current status

Early prototype and architecture pivot. The repository currently has a Rust/wgpu Vulkan bootstrap, a software-rendered menu canvas, resource/asset foundations, and generic geometry/collision prototypes. CI has previously compile-checked Android ARM64, but this is **not yet an installable, device-validated editor/lab APK**. See PMCS/PROJECT_STATE.md, PMCS/ARCHITECTURE.md, PMCS/WEFT_AUDIT.md and PMCS/ROADMAP.md.

## Reuse policy

Weft is an architectural and component reference, not a whole-engine dependency. Its source is MPL-2.0; this repository's root package currently declares UNLICENSED while the workspace declares LGPL-3.0-or-later. Resolve that inconsistency and record exact file-level provenance and obligations before importing or distributing adapted Weft code. No Weft source has been integrated by this architecture/audit update.

## Build

Current desktop prototype:

    cargo run

See PMCS for verified capabilities, test evidence, constraints and next steps.
