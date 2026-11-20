# Technical Baseline — Draft

Prototype choices must be validated by CI and, ultimately, Android hardware.

## Reference
- Minecraft Java Edition 26.3 is the proposed behavioral baseline.
- Official metadata/CDN downloads are temporary, hash-verified, and never committed.
- Reference client JAR is test-oracle/metadata/assets material; it is not embedded or ported.

## Platform prototype
- **Window/input/lifecycle:** winit 0.30.13. Keep platform code behind a small internal interface.
- **Graphics:** wgpu 30.0.2 with only std, Vulkan, and WGSL features enabled. Explicitly select Vulkan at runtime; no silent GLES fallback.
- **Android:** aarch64 (ARM64) target. NativeActivity integration via winit android-native-activity feature for prototype; evaluate lifecycle and text-input needs before choosing app integration.
- **Vulkan target:** require API 1.1; query actual adapter/API and report unsupported hardware clearly.
- **Shaders:** WGSL prototype, evaluate shader portability/performance and native shader workflow before final renderer.
- **Language:** Rust stable; pin CI toolchain after prototype validation.

## Acceptance criteria
1. Linux CI builds.
2. Android ARM64 cross-compilation succeeds.
3. Runtime selects Vulkan only, reports adapter, API version, type, and limits.
4. Window/surface opens, clears, draws triangle.
5. Resize, suspend/resume, surface recreation tested on device.
6. No Mojang-owned assets/code included.

## Alternatives
- **ash direct Vulkan:** more direct control but more low-level surface/swapchain boilerplate. Revisit if wgpu limits required behavior or performance.
- **SDL3:** considered, but no need to imitate Minecraft's platform library. Validate Android dependency footprint only if revisited.
- **OpenGL ES:** deferred; prototype Vulkan-first.

Status: draft. Vulkan adapter/device initialization passed CI (commit `398377b`). Surface creation, configuration, resize handling, and a clear-color pass are implemented in commits `17e3ec9`, `5eb05c9`, `ced2af9`; CI is pending. Android runtime integration and device verification remain.
