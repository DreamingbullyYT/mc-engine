# Architecture Direction

## Product shape

One Android application with two integrated workspaces:
- **Weft Lab:** run projects, inspect logs, manage builds, test runtime and mods.
- **Weft Editor:** create/open projects, edit scenes and assets, inspect entities/components, configure project settings.

Both use the same engine runtime and project format. Avoid two independent applications or duplicated runtime implementations.

## Layering target

1. **Platform layer:** Android lifecycle, input, files, permissions, display/surface, audio.
2. **Engine core:** application lifecycle, time, events, resources, project loading, scene/world abstraction.
3. **Rendering:** backend abstraction plus distinct 2D and 3D pipelines. Vulkan/wgpu are evaluated rather than assumed to be interchangeable on every device.
4. **Scene and component model:** general-purpose entities, components, systems, serialization, hierarchy.
5. **Physics:** 2D and 3D interfaces/backends; voxel collision becomes an optional feature rather than a universal assumption.
6. **Asset pipeline:** import, metadata, caching, runtime loading, editor previews.
7. **Scripting/modding:** stable SDK/ABI; native Rust modules are trusted code. Investigate WASM or another sandbox for untrusted mods.
8. **Tools:** editor, lab, project manager, build and diagnostics UI.

## Upstream adaptation policy

- Start from upstream Weft and preserve working renderer, ABI/SDK, asset, platform and mod systems where suitable.
- Isolate voxel-specific assumptions (16³ chunks, terrain generation, voxel interactions, game-specific UI/client/server) behind optional modules.
- The base game should remain a sample/game module, not define the engine's universal data model.
- Build a small vertical slice before broad refactoring: Android app launch -> render a simple 2D scene -> render a simple 3D scene -> load a project.
- Do not design every future feature before the first vertical slice works.

## Constraints

- Android-first, touch-friendly UI.
- Avoid requiring a desktop workflow for ordinary project testing.
- Local Rust compilation on Android must be proven with a minimal experiment; cross-compiling on CI remains the fallback.
- Native mods execute with host process privileges. Never describe them as sandboxed.


## Current source audit

See [ENGINE_AUDIT.md](ENGINE_AUDIT.md) for the initial source-level audit of the imported Weft code, evidence paths, and recommended extraction sequence. The audit is not a build report; baseline CI evidence is still required before broad refactoring.

## Android app shell boundary

The imported `engine/crates/android` entry crate is game-specific: it unpacks `assets/game.zip` and calls the voxel game's `run_android`. Keep that upstream path intact. The neutral Android app shell will be a separate `weft_android_shell` crate using winit + `weft_render` + Vulkan, with no dependency on game content or `mods/base`. See [M2 Android shell design](M2_ANDROID_SHELL.md).
