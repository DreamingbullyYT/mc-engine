# Decisions — Weft Engine Pivot

## 2026-11-30 — Android-first hybrid Weft Engine

**Status: ACCEPTED by user.**

User choices:
- Platform: Android.
- Application: both Weft Lab and Weft Editor in one application.
- Strategy: hybrid — preserve useful existing mc-engine foundations, selectively adapt Weft components, and replace parts that limit a general-purpose engine.

Consequences:
1. DreamingbullyYT/mc-engine remains the target repository.
2. The product direction changes from Minecraft-Java-first parity to an Android-first general-purpose Rust engine intended to grow toward Godot-class 2D/3D capabilities.
3. Weft is a source and architecture candidate, not a wholesale base to merge.
4. The engine core must not depend on voxel chunks, Minecraft gameplay, or the Weft base game.
5. One Android app must contain Lab and Editor modes, sharing the same runtime.
6. 2D and 3D rendering and physics must be independent systems over shared core/platform services.
7. Native Rust mods and local compilation remain goals; on-device compilation is a research gate, not a current capability claim.
8. No code from Weft is imported until exact files, source revision, MPL-2.0 obligations, existing project license metadata and dependency impact are reviewed.
9. The root package's UNLICENSED declaration and workspace LGPL-3.0-or-later declaration must be reconciled before reuse/distribution decisions.
10. CI compile success is not equivalent to APK installation or physical-device validation.

Supersedes the previous active objective of completing Minecraft Java 26.3 parity before designing modding. Previous parity and geometry work remains historical/reusable test material.
