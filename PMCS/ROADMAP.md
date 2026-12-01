# Roadmap

Work in small verified increments. Keep the active branch on `main` and commit frequently.

## M0 — Reset and provenance
- [x] Preserve previous project on archive branch.
- [x] Mark archive as historical.
- [x] Record upstream Weft baseline and license.
- [x] Import upstream source as a clearly documented pinned source snapshot (`PMCS/UPSTREAM.md`).
- [ ] Verify license notices and dependency licenses.

## M1 — Upstream baseline
- [x] Bring the pinned Weft source into this repository as a direct source snapshot under `engine/`.
- [x] Reproduce the selected upstream workspace build on Linux CI before behavior changes.
- [x] Record known upstream limitations and platform build matrix.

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

## M1 verification evidence (2026-12-01)

- Selected upstream source snapshot: 433/433 files present under the chosen engine-related workspace paths (engine, Android, ABI, SDK, noise/render crates, Vulkan/wgpu backends, workspace manifests/lockfile and license); 228/228 files under `crates/engine/assets/` are present. Compared against pinned upstream commit `a263e71763d2de7fe2fc7d650b4e548ae212d164`.
- GitHub Actions run #15, commit `713fbcdb671d20bb68d9fd5d0c9bd26de527ea6b`: `cargo metadata --locked --format-version 1`, `cargo check --workspace --all-targets --locked`, and `cargo test -p weft_render --lib --locked` all passed on GitHub-hosted Ubuntu x86_64 with Rust 1.100.1.
- Run #16 for the fully restored asset snapshot, commit `3144879d7f9504a558992a7d7ed076511f8ac742`, completed successfully: locked metadata, full workspace check, and renderer tests all passed.
- Run #19, commit `55d7dc304bb0b1dc65c5b0da53921166adef1ba1`: Linux workspace check passed and Android arm64 `cargo check --workspace --all-targets --target aarch64-linux-android --locked` passed after installing NDK 27.2.12479018 and Android platform 35.
- Platform matrix: Linux x86_64 workspace check and renderer unit tests = PASS; Android arm64 workspace cross-check = PASS (run #19); Windows/macOS = NOT TESTED. Android cross-check is not an APK build or device test.
- Known limitations remain as listed in `PMCS/ENGINE_AUDIT.md`: the imported app loop/world/physics/content APIs remain voxel/game-oriented; renderer is low-level rather than a full scene API; Android Vulkan capability/device validation remains outstanding.

M1 is considered complete for the pinned Linux workspace baseline only. Android workspace cross-compilation is now verified; Android app shell and device runtime remain M2 work.
