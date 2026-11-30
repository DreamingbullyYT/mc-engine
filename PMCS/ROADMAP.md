# Weft Engine Roadmap

**Target:** Android-first general-purpose Rust engine with one app containing Weft Lab and Weft Editor. This roadmap supersedes the earlier Minecraft-Java-first milestone ordering.

## M0 — Direction and source audit
- [x] User selected Android as primary platform.
- [x] User selected one application containing both Lab and Editor.
- [x] User selected hybrid reuse: preserve good existing code, selectively adapt Weft, replace limitations.
- [x] Inspect current mc-engine package, Android entry, renderer, CI, PMCS and license declarations.
- [x] Inspect Weft workspace, render backends, Android packaging, SDK/mod loader, camera and voxel physics.
- [ ] Complete file-level license/provenance matrix before importing source.
- [ ] Decide exact Weft source commit/tag to pin for any future adaptation.
- [ ] Reconcile root package UNLICENSED with workspace LGPL-3.0-or-later.

## M1 — Android installable baseline
- [ ] Build an installable ARM64 APK from the existing mc-engine runtime.
- [ ] Add reproducible debug APK packaging/signing in GitHub Actions.
- [ ] Add app identity, icon, version metadata and crash/log export.
- [ ] Validate launch, touch, pause/resume, back navigation, resize/rotation, Vulkan surface recovery and storage on a physical Android device.
- [ ] Keep Linux format, lint, tests and build green.

## M2 — Weft Lab + Editor application shell
- [ ] One APK with a clear Lab / Editor mode switch.
- [ ] Lab dashboard with device/GPU information, FPS, frame time, memory and test results.
- [ ] Editor shell with project browser, viewport, scene tree, inspector and console placeholders.
- [ ] Touch-first responsive layout and persistent test logs.
- [ ] Add automated startup and navigation smoke tests.

## M3 — General renderer foundation
- [ ] Audit current wgpu path and Weft's backend-neutral renderer.
- [ ] Define resource, pipeline, render-pass, command submission and surface recovery contracts.
- [ ] Implement a minimal 2D sprite renderer and deterministic 2D test scene.
- [ ] Implement a minimal general 3D mesh/material renderer and deterministic 3D test scene.
- [ ] Keep voxel terrain as an optional renderer module.
- [ ] Add GPU validation and frame-time diagnostics.

## M4 — Scene and project model
- [ ] Define versioned project and scene formats.
- [ ] Implement scene tree, nodes, components, properties and lifecycle.
- [ ] Add serialization, migrations, undo/redo foundation and asset references.
- [ ] Make Lab and Editor operate on the same runtime scene data.

## M5 — Physics
- [ ] Define independent Physics 2D and Physics 3D APIs.
- [ ] Evaluate Rapier/Parry and other Rust candidates by license, Android support, performance and editor integration.
- [ ] Add collision, rigid bodies, joints and deterministic test scenes.
- [ ] Isolate the existing voxel collision adapter from general physics.

## M6 — Engine services
- [ ] Asset import pipeline, asynchronous loading, cache and editor previews.
- [ ] UI system, input/action maps, audio and animation.
- [ ] Diagnostics, profiler, memory reporting and crash recovery.
- [ ] Mobile lifecycle and low-memory handling.

## M7 — Modding and local build
- [ ] Define stable versioned mod ABI and public Rust SDK.
- [ ] Add dependency resolution, package validation, lifecycle, diagnostics and examples.
- [ ] Add native trusted-mod loading.
- [ ] Prototype Rust mod compilation on Android; measure download size, storage, build time, memory and thermal impact.
- [ ] Evaluate WASM/script sandbox for untrusted mods.
- [ ] Verify ABI mismatch and malicious/invalid package rejection.

## M8 — Editor capability
- [ ] Project creation/open/save.
- [ ] Scene tree editing, inspector, asset browser and viewport controls.
- [ ] Touch selection, move/rotate/scale gizmos, undo/redo.
- [ ] Import/export and run project from editor.
- [ ] Mod management and build feedback.

## M9 — Benchmark and release gates
- [ ] Establish repeatable Android 2D and 3D benchmark scenes.
- [ ] Compare against Godot on the same device and matched settings.
- [ ] Publish performance and feature coverage with reproducible data.
- [ ] Define compatibility, save format, ABI and upgrade policy.
- [ ] Only claim engine-level competition where tests demonstrate it.

## Rules
- Push small, verified milestones frequently.
- Do not claim an APK or device test exists until the artifact is produced and installed.
- No wholesale Weft merge and no code reuse before file-level license/provenance review.
- Keep optional features out of the core until a real test case needs them.
