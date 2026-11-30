# Roadmap

Work in small verified increments. Keep the active branch on `main` and commit frequently.

## M0 — Reset and provenance
- [x] Preserve previous project on archive branch.
- [x] Mark archive as historical.
- [x] Record upstream Weft baseline and license.
- [ ] Import upstream source with full history/provenance or a clearly documented source snapshot.
- [ ] Verify license notices and dependency licenses.

## M1 — Upstream baseline
- [x] Bring the pinned Weft source into this repository as a direct source snapshot under `engine/`.
- [ ] Reproduce upstream build on CI before changing behavior.
- [ ] Record known upstream limitations and platform build matrix.

## M2 — Android app shell
- [ ] Build/install a minimal Android APK.
- [ ] Handle lifecycle, surface recreation, touch, keyboard and safe-area changes.
- [ ] Add integrated Lab and Editor navigation.
- [ ] Prevent black screens after background/resume.

## M3 — General-purpose rendering
- [ ] Render a simple 2D scene.
- [ ] Render a simple 3D scene.
- [ ] Separate game/voxel assumptions from renderer APIs.
- [ ] Add device capability and performance diagnostics.

## M4 — Projects and scenes
- [ ] Define project format and versioning.
- [ ] Define general scene/entity/component model.
- [ ] Serialize and reload a minimal scene.
- [ ] Make base voxel game a module/sample, not the engine's required project.

## M5 — Physics
- [ ] Define physics interfaces.
- [ ] Add minimal 2D physics path.
- [ ] Add minimal 3D physics path.
- [ ] Keep voxel collision optional.

## M6 — Assets and tools
- [ ] Asset import, cache and resource lifecycle.
- [ ] Project browser and file explorer.
- [ ] Logs, progress, diagnostics and crash reports.
- [ ] Editor scene hierarchy and inspector.

## M7 — Modding and local builds
- [ ] Audit and stabilize public mod SDK/ABI.
- [ ] Document trusted native Rust mods.
- [ ] Prototype Android local compilation with a tiny crate.
- [ ] Measure memory, storage, build time and thermal impact.
- [ ] Evaluate WASM sandboxing for untrusted mods.

## M8 — Performance and release quality
- [ ] Benchmark matched 2D and 3D scenes against Godot on the same device.
- [ ] Profile CPU, GPU, memory, loading and battery.
- [ ] Add regression tests and reproducible Android builds.

No milestone is complete merely because files exist; require build/test evidence.
