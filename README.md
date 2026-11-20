# mc-engine

A Minecraft Java Edition-compatible engine built from scratch.

## Current goal

First, achieve a playable vanilla experience. The modding API is intentionally postponed until the vanilla engine is working and validated.

## Principles

- Reimplement behavior independently; use other implementations only as references when needed.
- Keep implementations minimal without sacrificing behavior, correctness, testability, or future API hooks.
- Prioritize vanilla parity over adding custom gameplay.
- Keep platform-specific code separated from engine core.
- Android is a target platform, not the primary development environment.
- Maintain PMCS project memory and decisions as the project evolves.
- Test continuously and keep CI reproducible.

## Run the desktop prototype

Requirements: Rust stable, a working Vulkan driver/loader, and a desktop windowing environment.

```sh
cargo run
```

The Linux desktop prototype boots into an interactive, original Minecraft-inspired title menu rendered through Vulkan. CI also publishes a short-lived `mc-engine-linux-debug` artifact from successful builds so it can be downloaded without setting up Rust. Controls: mouse hover/click, Up/Down to select, Enter to activate, Escape to go back, and Quit Game to exit. The UI includes Options toggles and placeholder Video Settings, multiplayer, world-selection, and Realms screens. This is UI scaffolding only: it is not Minecraft's original menu/assets, and game/world/network actions are not implemented.

\n## Asset/resource foundation\n\n`AssetManager` reads namespaced resources from ordered filesystem roots using IDs such as `minecraft:textures/block/stone.png`. It validates resource IDs, prioritizes the most recently added root for overlays, and canonicalizes paths to prevent traversal or symlink escape. `VersionAssets` parses the asset-index descriptor from version metadata; `AssetIndex::parse_verified` checks the index JSON SHA-1; `read_indexed` reads objects from `assets/objects/<prefix>/<sha1>` and verifies declared size and object SHA-1. `ImageData::decode_png` converts PNG variants into RGBA bytes for GPU upload (not yet wired to the renderer). It is not yet connected to official version metadata downloads or the renderer.\n\nSee [PMCS](PMCS/PROJECT_STATE.md) and [Roadmap](PMCS/ROADMAP.md).
