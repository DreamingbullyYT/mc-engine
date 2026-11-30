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
- The new shell depends on `winit`, `weft_render`, and `weft_vulkan`; it does **not** depend on `weft_engine`, game content registries, game saves, `mods/base`, or `game.zip`.
- Use `winit`'s Android NativeActivity integration and the existing backend-neutral renderer interface. Start with Vulkan on Android, matching the imported upstream Android path; capability/device validation remains mandatory.
- Keep the existing `weft_android` crate unchanged as the imported game launcher/reference. The APK build selects only `weft_android_shell`, so the two `libmain.so` outputs are never linked together.

## Minimal first slice

1. NativeActivity starts and creates a window.
2. Vulkan backend attaches to the window and clears/presents a frame.
3. Draw a small neutral shell screen with Lab and Editor destinations.
4. Touch selects a destination; back/navigation returns to the shell.
5. Handle surface suspend/resume and resize without retaining a stale surface.
6. Store only shell settings/cache in app storage; no game unpack step.

The first slice is a shell proof, not a finished editor, scene graph, or game runtime.

## Build and verification

- Add `aarch64-linux-android` to CI and install a pinned Android NDK toolchain.
- First gate: `cargo check --workspace --all-targets --target aarch64-linux-android --locked`.
- Next gate: build only `weft_android_shell` as a release `cdylib`, package it with the Android manifest/resources, and produce a signed or debug-signed APK.
- Record APK build success separately from install/launch/device tests. A Linux or cross-compilation pass is not proof of runtime surface lifecycle or Vulkan compatibility.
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
- A frame is presented through the Vulkan backend.
- App can background/resume and recreate the surface without a black-screen lockup.
- Build and device evidence are linked in PMCS.
