# Decision 0002 — Graphics/platform prototype

**Status:** Prototype choice; not a final architecture lock.

## Context
We need an Android-capable engine and a desktop/CI development path. We want Vulkan 1.1 on Android and to avoid premature platform-specific complexity.

## Choice to test
- winit 0.30.13 for window, input, and lifecycle abstraction.
- wgpu 30.0.2, built with only std, Vulkan, and WGSL features.
- Vulkan must be explicitly selected at runtime; no automatic GLES fallback in the prototype.
- Android ARM64 cross-compile CI check added.

## Why
This is a fast way to verify window and GPU integration across Linux and Android. wgpu is not accepted as final until tests prove it can support the required rendering and performance. If it limits us, evaluate ash/direct Vulkan.

## Acceptance
Linux CI build, Android ARM64 compile, Vulkan-only runtime adapter/API reporting, window and surface, clear and triangle, lifecycle testing on device.

## Revisit
After first working prototype, review performance, API overhead, renderer feature requirements, native shader workflows, Android lifecycle/input, and dependency footprint.
