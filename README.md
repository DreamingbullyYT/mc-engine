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

## Status

Project initialization. No engine implementation exists yet.

See [PMCS](PMCS/PROJECT_STATE.md) and [Roadmap](PMCS/ROADMAP.md).
