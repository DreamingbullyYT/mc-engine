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

## Current prototype

The Linux desktop prototype boots into an interactive, original Minecraft-inspired title menu rendered through Vulkan. It includes title, options/video settings placeholder, multiplayer/world-selection/realms placeholder screens, mouse hover/click, Escape navigation, and quit. This is UI scaffolding only: it is not Minecraft's original menu/assets, and game/world/network actions are not implemented.

See [PMCS](PMCS/PROJECT_STATE.md) and [Roadmap](PMCS/ROADMAP.md).
