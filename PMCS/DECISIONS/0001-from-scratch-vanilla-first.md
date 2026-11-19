# ADR 0001 — Build from scratch, vanilla first

- Status: Accepted
- Date: 2026-11-20

## Context
The previous approach depended on another engine's architecture and encountered compatibility and integration limitations. The new project should own its architecture and prove it can run the game before designing a modding API around it.

## Decision
Build mc-engine independently from scratch. The first major goal is a playable vanilla Minecraft Java Edition experience. The modding API is postponed until that milestone.

## Consequences
- We own all architectural decisions and code.
- The project will be larger and require substantial validation.
- External implementations may be studied as references, but implementation must be independently written.
- API hooks and extensibility are not to be prematurely implemented; however, avoid architecture choices that needlessly prevent future extension.
- CI and PMCS are part of the project from the start.
