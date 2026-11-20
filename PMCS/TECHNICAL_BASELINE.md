# Technical Baseline — Draft

This is a prototype choice, not a permanent lock. Validate it by compiling on CI and, ultimately, testing on Android hardware.

## Target reference
- Minecraft Java Edition 26.3 is the proposed behavioral baseline.
- Reference downloads are temporary, fetched from Mojang's official metadata/CDN, hash-verified, and never committed.
- A reference client JAR is metadata/assets/test-oracle material; it is not embedded or ported into our engine.

## Proposed platform layer
- **Window/input/lifecycle:** winit 0.30.x. Its documented Android backend uses android-activity glue; 64-bit ARM Android is a Tier 1 target. Keep platform code behind our own small interface.
- **Graphics prototype:** wgpu 30.x, with Vulkan backend explicitly selected for the Android/Linux prototype. This gives a shared GPU abstraction and supported Vulkan on Linux/Android, while avoiding early platform-specific Vulkan surface boilerplate. Evaluate the cost and limitations before accepting it as final.
- **Vulkan target:** require Vulkan 1.1 on supported Android devices. The prototype must query the actual adapter/device API version and reject/report below-target devices. Do not silently fall back to GLES in this phase.
- **Shader approach:** prototype WGSL first; assess shader portability/performance and possible native SPIR-V workflow before renderer implementation.
- **Language:** Rust stable, pinned in CI via toolchain file after baseline prototype.

## Prototype acceptance criteria
1. Linux CI compiles the platform/rendering prototype.
2. Android aarch64 cross-compilation succeeds.
3. Vulkan backend is selected explicitly (not automatic GL fallback).
4. Runtime reports adapter name, API version, device type, and relevant limits.
5. Create window/surface, clear screen, draw a triangle.
6. Lifecycle handling (suspend/resume, resize, surface recreation) is tested on an Android device.
7. No Minecraft code/assets are included in the prototype.

## Alternatives considered
- **ash direct Vulkan:** maximum control and direct Vulkan, but more surface/device/swapchain boilerplate and platform integration. Revisit if wgpu blocks required renderer behavior or performance.
- **SDL3:** attractive due Minecraft 26.3's reported SDL3 use, but matching behavior is not a goal; test Android integration and dependency footprint before adopting.
- **OpenGL ES:** not selected for this prototype; user wants Vulkan 1.1 first.

## Status
Draft, not approved as final. Actual CI and device results decide.
