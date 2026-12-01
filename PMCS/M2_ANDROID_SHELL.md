# M2 — Android app shell design

Updated: 2026-12-01

## Goal

Produce a minimal installable Android app for the general-purpose Weft Engine direction. The APK must open without a Minecraft/base-game mod, game save, or `assets/game.zip`. It should provide one app with two initial destinations: **Lab** and **Editor**.

## Current upstream constraint

The imported `engine/crates/android` crate is not a neutral app shell. Its `android_main`:
- expects `assets/game.zip` and unpacks a game into app storage;
- creates game/mod/resource-pack directories;
- parses game launch options;
- calls `weft_engine::run_android`, which enters the voxel game's `App` loop.

Do not remove or rewrite this upstream behavior as part of the shell. Preserve it as the optional game-specific Android entry point.

## Selected separation

- Add a new `weft_android_shell` crate under `engine/crates/android-shell`.
- Its Android shared library is named `main` (`libmain.so`) for NativeActivity loading.
- The APK manifest points to this shell library.
- The new shell must not depend on `weft_engine`, game content registries, game saves, `mods/base`, or `game.zip`.
- Use `winit`'s Android NativeActivity integration. The current workspace pins winit 0.30; its Android glue is `android-activity 0.6`, enabled with the `android-native-activity` feature. Consume the re-exported activity type from winit to avoid a duplicate glue version.
- The imported `weft_vulkan` and `weft_wgpu` backends are currently game-oriented: both require a 65,536-entry texture binding table and advanced descriptor/indexing features. Do not instantiate either for a neutral shell until a low-requirement presentation path or explicit backend capability profile exists. See `PMCS/ENGINE_AUDIT.md`.
- Keep the existing `weft_android` crate unchanged as the imported game launcher/reference. The APK build selects only `weft_android_shell`, so the two `libmain.so` outputs are never linked together.

## Current implementation slice

- Added `engine/crates/android-shell` as a separate `weft_android_shell` cdylib package, with NativeActivity entrypoint wired through winit 0.30's `android-native-activity` integration.
- The first code slice creates and owns a winit window on `resumed`, drops it on `suspended`, and exits on a close request.
- This is lifecycle/window scaffolding only: it does not draw or present a frame yet, and no APK is packaged.
- The workspace and lockfile include the new crate. GitHub Actions run #23 (`46628318515`, commit `58d60bbc...`) completed successfully: Linux `cargo check --workspace --all-targets --locked` and renderer tests passed; Android `cargo check --workspace --all-targets --target aarch64-linux-android --locked` passed. This verifies compilation of the new crate in both CI jobs, not Android runtime behavior.
- Added a minimal NativeActivity manifest at `android/AndroidManifest.xml` and an Android ARM64 debug-APK packaging job to the existing workflow. Run #24 (`46716140626`) is currently validating the APK build/package/sign path; do not mark the APK gate complete until the artifact is uploaded successfully.

## Minimal first slice

1. NativeActivity starts and creates a window.
2. A minimal renderer attaches to the Android window and clears/presents a frame.
3. Draw a small neutral shell screen with Lab and Editor destinations.
4. Touch selects a destination; back/navigation returns to the shell.
5. Handle surface suspend/resume and resize without retaining a stale surface.
6. Store only shell settings/cache in app storage; no game unpack step.

The first slice is a shell proof, not a finished editor, scene graph, or game runtime.

## Build and verification

- [x] Add `aarch64-linux-android` to CI and install a pinned Android NDK toolchain.
- [x] First gate: `cargo check --workspace --all-targets --target aarch64-linux-android --locked` passed in GitHub Actions run #19, commit `55d7dc304bb0b1dc65c5b0da53921166adef1ba1` (job: Android ARM64 workspace check).
- [x] Re-check after adding `weft_android_shell`: Linux workspace check and renderer tests, plus Android ARM64 workspace check, all passed in Actions run #23 (`46628318515`).
- [ ] Next gate: build only `weft_android_shell` as a release `cdylib`, package it with the Android manifest/resources, and produce a signed or debug-signed APK.
- [ ] Install and launch the APK on a physical Android device; verify Vulkan presentation, touch and lifecycle.
- Record APK build success separately from install/launch/device tests. A cross-compilation pass is not proof of an APK or device runtime.
- Do not claim Android complete until the APK is installed and launched on a physical Android device.

## Non-goals for M2

- No port of the voxel game UI.
- No base-game mod or Minecraft asset download.
- No full scene/editor implementation.
- No Android local Rust mod compilation yet (that belongs to M7).
- No forced extraction of game-specific code from `weft_engine`; keep M2 small and isolated.

## Acceptance

- APK installs and opens without game assets/mods.
- Lab and Editor entry destinations are reachable in the same app.
- A frame is presented through a suitable minimal backend.
- App can background/resume and recreate the surface without a black-screen lockup.
- Build and device evidence are linked in PMCS.
