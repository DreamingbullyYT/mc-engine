# Weft / mc-engine Initial Audit

**Date:** 2026-11-30  
**Target repository:** DreamingbullyYT/mc-engine (private, default branch main)  
**Reference repository:** Weft-Rust/Weft (public, default branch master)  
**Scope:** read-only source and architecture audit. No Weft source was copied in this audit.

## Executive result

The hybrid direction is viable, but neither repository is currently a Godot-class general-purpose engine.

- mc-engine is the writable target and already contains Android NativeActivity/winit bootstrap, wgpu/Vulkan presentation, asset/resource foundations, geometry/collision prototypes, and CI for Android ARM64 compilation.
- Weft has a more mature voxel-game runtime, a native Rust mod ABI/SDK, a public base-game mod, and a dedicated Android APK packaging script.
- Weft's separation of the base game from the mod API is valuable. Its engine is still strongly voxel-game oriented; it is not a ready-made universal 2D/3D engine.
- The best route is to preserve mc-engine's current bootstrap and generic foundations, adapt selected Weft render/modding ideas behind our own contracts, and build independent 2D/3D/scene/editor systems.
- No installable APK or physical-device validation is currently evidenced by the inspected mc-engine CI. Its Android workflow builds and uploads a shared library, not an APK.

## Weft findings

### Repository and build
- Workspace uses Rust edition 2024 and declares Rust 1.95+.
- License is MPL-2.0.
- Workspace includes crates, backends, mods and mods/base/api.
- Rendering dependencies include both ash/Vulkan and wgpu; the desktop app registers both backends.
- Android has a dedicated weft_android cdylib, uses winit's Android NativeActivity integration and registers the Vulkan backend.
- .github/android/build.py builds aarch64-linux-android, packages libmain.so, mod libraries and assets/game.zip into an APK, and uses Android SDK/NDK plus JDK tooling. The manifest requires ARM64 Vulkan 1.1 and Android API 26 (Android 8.0).
- The public README says the project is Early and that the mod interface/save format may change.

### Good candidates to adapt
- weft_render defines a backend-neutral low-level rendering interface, command list, resource handles and shader abstraction.
- Separate Vulkan and wgpu backend crates provide a useful backend boundary.
- weft_abi and weft_sdk establish a public, versioned native mod contract.
- The loader discovers native libraries and rejects incompatible ABI versions rather than attempting an unsafe load.
- The base game lives in mods/base and uses the public SDK; mods/testmod demonstrates extension/replacement without editing the base game.
- Diagnostics, frame samples, GPU timings, debug overlays and hot-reload workflows are worth studying.

### Limits and non-reusable assumptions
- The engine crate still contains game-specific client, server, voxel world, screens, HUD, block/entity rendering and session code. The base game being a mod does not make all of weft_engine game-agnostic.
- The world is based on cubic 16×16×16 chunks and GPU terrain generation. This is appropriate for a voxel module, not a universal scene/world representation.
- The physics implementation is specialized around voxel block collision, AABB movement, solid structures and convex contacts. It is not a general 2D/3D rigid-body physics stack.
- shot::top_down is a camera pose looking down at the player; the camera documentation says the world still loads around the player, not around the camera. It is not a 2D renderer or 2D scene system.
- The SDK has UI, models, animations, effects and camera extensions, but does not expose a complete independent 2D sprite/tilemap renderer or general scene editor API.
- Native libraries loaded into the process are trusted native code, not sandboxed. ABI versioning protects compatibility, not security.
- The docs demonstrate Cargo builds for mods, generally on a development computer. The Android package includes prebuilt native libraries; there is no verified on-device Rust compiler/build environment in the inspected project.

## mc-engine findings

### Existing strengths to preserve
- Rust workspace and platform separation already exist.
- src/platform.rs has a winit Android NativeActivity entry point and desktop event-loop path.
- src/renderer.rs already creates a Vulkan-only wgpu instance, surface, device, swapchain configuration and fullscreen texture presentation path.
- Asset foundations include namespaced resource IDs, ordered roots, path validation, asset-index/object verification and PNG decoding.
- Geometry foundations include AABB/ray math, voxel DDA and generic swept-AABB/collision-shape fixtures.
- CI runs formatting, Clippy, workspace tests/build, Android ARM64 cargo check, and builds/uploads libmc_engine.so.

### Gaps for the new target
- Renderer is currently a menu-canvas presentation path, not a reusable 2D/3D render graph.
- No independent 2D sprite/tilemap renderer, general 3D scene renderer, scene tree, editor, physics engine, audio/animation services or full project pipeline are evidenced in the inspected source.
- Android CI does not currently produce an installable APK.
- No physical Android runtime test is recorded in the inspected PMCS snapshot.
- Current PMCS still describes Minecraft Java 26.3 parity as the primary objective and modding as deferred; this is superseded by the 2026-11-30 pivot.
- Root package metadata says license = UNLICENSED, while [workspace.package] says LGPL-3.0-or-later. Resolve this before selecting a distribution/reuse policy.
- Existing horizon-* crates and their recorded provenance/licensing need a fresh file-level audit before they are retained, modified or distributed under the new product direction.

## Reuse decision

**Decision: hybrid architecture; no direct Weft source import in this audit.**

1. Keep the existing Android bootstrap and wgpu baseline initially.
2. Preserve tested asset/resource and geometry utilities.
3. Prototype a Weft-inspired backend-neutral renderer boundary without importing the full voxel client.
4. Evaluate Weft's ABI/SDK/mod-loader as the leading modding reference, with a stricter trust model and a separate on-device compilation feasibility gate.
5. Keep Weft's voxel world, base game, voxel physics and camera behavior outside the general core; optionally adapt them as a sample voxel module.
6. Record exact source commit, files, license, notices, dependency changes and tests for every future adapted component.

## Required next audit items

- Inspect the full renderer command/resource lifecycle and surface-loss behavior in both projects.
- Map existing mc-engine modules and their actual dependencies; identify what is generic versus Minecraft/Horizon-specific.
- Audit every horizon-* crate's provenance and license.
- Decide whether the initial Android UI remains entirely inside the NativeActivity/winit runtime or needs a separate Android UI host; avoid two independent render loops.
- Prototype and validate an installable Android APK before expanding engine features.
- Pin a Weft commit/tag only after the above audits and license review.
