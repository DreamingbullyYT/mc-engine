# Weft Engine Architecture

**Status:** accepted direction, 2026-11-30. This supersedes the earlier Minecraft-Java-first architecture as the active product direction. Historical Minecraft parity work remains useful as a sample workload and reusable test foundation, not as the engine's sole purpose.

## Product constraints

- Android-first; Android ARM64 is the primary runtime and user-test target.
- One Android application contains two modes: **Weft Lab** and **Weft Editor**.
- Hybrid strategy: preserve proven code already in this repository; selectively adapt Weft components after file-level audit; replace or isolate Weft systems coupled to voxel gameplay.
- General-purpose 2D and 3D engine. Voxel/Minecraft-like functionality is an optional module or sample game, not a mandatory engine dependency.
- Modding and local compilation remain core goals. Native extensions are trusted-code only unless isolated; investigate a sandboxed WASM/script path for untrusted mods.
- Do not claim Godot parity or superiority without repeatable benchmarks and feature gates.

## Dependency direction

    Android App
      ├── Weft Lab (test scenes, diagnostics, profiler)
      └── Weft Editor (projects, scene tree, inspector, assets, viewport)
                     |
                 Engine Runtime
      ├── Platform + Input + Lifecycle
      ├── Core (math, time, jobs, events, errors)
      ├── Asset / Resource Pipeline
      ├── Scene + Component Model
      ├── Renderer API
      │    ├── 2D Renderer
      │    ├── 3D Renderer
      │    └── Optional Voxel Renderer
      ├── Physics API
      │    ├── Physics 2D
      │    ├── Physics 3D
      │    └── Optional Voxel Collision
      ├── UI / Audio / Animation
      ├── Mod Runtime + ABI
      └── Diagnostics + Profiling

The editor and Lab use the same runtime and resource pipeline as exported games. They must not become separate engines.

## Subsystem contracts

### Platform and application host
- First Android host should reuse the current winit Android NativeActivity entry point until an actual limitation is demonstrated.
- Own Android lifecycle, Vulkan surface, touch, keyboard, back navigation, storage and app-private paths.
- Keep Android APIs out of core/game modules.
- Desktop remains a development/CI target, not a requirement to ship a desktop editor in this phase.

### Core
- Own time, frame/tick scheduling, math types, identifiers/handles, event dispatch, errors, job scheduling and serialization contracts.
- No Android, windowing, GPU or game-specific dependencies.

### Rendering
- Keep the renderer API backend-neutral.
- Shared low-level GPU resources, command submission, synchronization and diagnostics.
- Separate 2D sprite/tilemap and 3D mesh/material renderers above the common GPU layer.
- Render graph, resource lifetime, resize/surface-loss handling and profiling are explicit contracts.
- Voxel terrain/chunk meshing is an optional renderer module; it must not dictate the 2D or general 3D architecture.
- Current wgpu/Vulkan bootstrap remains the baseline until benchmarks justify another backend. Weft's backend-neutral render interface and Vulkan backend are candidates for selective adaptation, not automatic replacements.

### Scene and content model
- Expose an editor-friendly scene tree and component/property model.
- Permit data-oriented storage for high-count entities behind the scene API where useful.
- Avoid committing to a specific ECS dependency until the audit compares runtime cost, editor integration, serialization and Android footprint.
- Scenes must serialize deterministically with explicit schema versions and migrations.

### Physics
- Define separate 2D and 3D physics contracts.
- Keep voxel block collision as a separate optional adapter.
- The current mc-engine AABB/collision prototypes are geometry foundations, not a complete rigid-body physics engine.
- Weft's collision and movement code is voxel/gameplay-specific; do not treat it as general 2D/3D physics.

### Assets and resources
- Retain the current namespaced resource IDs, overlay roots, safe path handling, verified index/object parsing and PNG decode where tests continue to pass.
- Add import metadata, cache invalidation, asynchronous loading and editor previews through stable interfaces.
- Never commit proprietary Minecraft assets or binaries.

### Modding and local compilation
- Provide a stable, versioned ABI and a public SDK; mod code must not need private engine hooks for ordinary extensions.
- Native Rust libraries are powerful but execute with process privileges. Treat them as trusted code, validate package paths and metadata, and show clear trust warnings.
- Investigate on-device Rust compilation as a separate feasibility milestone (toolchain size, LLVM/linker, NDK, storage, thermal and memory costs). Do not promise it until an Android prototype builds and loads a mod on-device.
- Keep a sandboxed WASM or script route available for untrusted/community mods; decide the runtime only after measuring Android support and API needs.
- ABI mismatch must fail clearly and request rebuild rather than crash.

### Weft Lab
- Interactive test scenes for 2D rendering, 3D rendering, input/touch, physics, assets, animation, audio, mod loading and performance.
- Show FPS, frame time percentiles, CPU/GPU timings where available, memory, draw calls, asset counts, errors and device/GPU identity.
- Tests must be repeatable and report the exact scene/configuration used.

### Weft Editor
- Same Android app, initially touch-first and compact.
- Core panels: project browser, scene tree, viewport, inspector, asset browser, console and profiler.
- Collapsible panels and landscape/portrait responsive layouts; external keyboard/mouse support is useful but not required for first APK.
- The editor must create/edit the same project format that the runtime loads.

## Hybrid reuse matrix

| Existing source | Direction |
|---|---|
| mc-engine Android winit entry and wgpu/Vulkan bootstrap | Keep as the first Android baseline; harden lifecycle and package as APK |
| mc-engine asset/resource manager and safe path validation | Keep after regression tests and API cleanup |
| mc-engine generic AABB, ray and collision fixtures | Keep as geometry utilities; do not mislabel as full physics |
| mc-engine existing PMCS and CI | Keep and update to the new direction |
| Weft weft_render backend-neutral interface | Audit and selectively adapt if it improves the renderer contract |
| Weft Vulkan backend and GPU diagnostics | Audit for Android support, feature requirements, licensing and measurable value |
| Weft weft_abi, weft_sdk, mod loader and registration model | Strong candidates for design/adaptation; review ABI safety, lifecycle, trust model and license first |
| Weft base game, voxel world, chunk terrain and game-specific client | Keep out of the general-purpose core; optionally adapt as a voxel sample/module |
| Weft voxel collision and top-down camera | Not general 2D/3D subsystems; retain only inside a voxel module if useful |

No whole-engine merge. Every imported component needs a record of source repository, exact commit, files, license, notices, changes, dependency impact, tests and decision.

## Android delivery and validation

- CI must produce an installable, signed-for-testing ARM64 APK, not only a .so compile artifact.
- Preserve a reproducible debug signing path; release signing secrets must never be committed.
- Validate install, launch, pause/resume, rotation/resize, touch, keyboard/back, storage, Vulkan surface recreation, crash logs and app update behavior on the user's phone.
- CI compile success is not device validation. GPU behavior and performance require physical-device runs.

## Performance gates against Godot

Compare on the same Android device, OS, thermal state, resolution, refresh rate and workload. Record build flags and commit hashes. Use separate 2D and 3D scenes, fixed object counts and repeatable camera/input paths. Report median and p95/p99 frame times, memory, startup time and battery/thermal behavior. Do not optimize from FPS alone or claim victory from unmatched scenes.

## Modularity rules

- Keep a modular monolith until crate boundaries materially improve build isolation, testability or platform/dependency separation.
- Small, explicit interfaces; avoid speculative plugin hooks.
- Preserve existing public contracts unless a documented decision approves a change.
- No duplicated systems; audit before adding a dependency.
- Profile before performance work. Keep code readable; do not minify.
- Update PMCS in the same change as architecture, API, workflow or milestone changes.
