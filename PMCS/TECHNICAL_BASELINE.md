# Technical Baseline — Draft

Prototype choices require CI and real Android validation.

## Reference
- Minecraft Java Edition 26.3 is proposed as behavior baseline.
- Official metadata/CDN references are temporary and hash-verified; no proprietary files are committed or ported.

## Prototype stack
- Window/input: winit 0.30.13.
- Graphics: wgpu 30.0.2, std + Vulkan + WGSL; Vulkan selected explicitly.
- Android: ARM64; winit NativeActivity integration is a prototype option, lifecycle/text input must be tested.
- Vulkan target: 1.1 goal; query runtime support and fail clearly if unsupported.
- Rust stable; pin after prototype validation.

## Acceptance
1. Linux CI build.
2. Android ARM64 cross-compile.
3. Vulkan runtime adapter reporting and device selection.
4. Window/surface clears, triangle and cube render.
5. Resize and lifecycle/surface recreation tested on device.
6. No Mojang proprietary assets/code included.

## Alternatives
- ash: reconsider if wgpu cannot meet requirements.
- SDL3: only reconsider for Android integration/dependency reasons.
- GLES: deferred, Vulkan-first.

Status: adapter/device, surface/swapchain, clear pass, triangle pipeline/draw validated in CI run `44695883007` on commit `858a6f4` (Linux checks and Android ARM64 compile passed). Depth-tested cube is implemented in `be0d6e9` and pending CI. Android runtime/hardware validation remains outstanding.
