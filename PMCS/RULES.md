# Project Rules

1. Vanilla gameplay and observable behavior are the first priority.
2. Do not begin the modding API until the engine reaches a playable vanilla milestone.
3. Reuse/adapt excellent existing code when it materially accelerates progress and is permitted by its exact license. Preserve source provenance, required notices, and license obligations; modularize and simplify safely. Do not copy blindly or merge entire engines.
4. Prefer the smallest implementation that preserves correctness, complete functionality, testability, and maintainability.
5. Do not optimize by deleting functionality, important abstractions, or test coverage.
6. Keep platform-specific code out of engine core.
7. Android is a target platform; desktop/CI is the initial development and validation environment.
8. Add tests with systems, and add regression tests for fixed bugs.
9. Keep PMCS updated: decisions, state, tests, failures, and next steps.
10. Do not commit Mojang-owned game files, assets, credentials, tokens, or private test secrets.
11. CI must not expose secrets to untrusted pull requests or fork workflows.
12. Do not claim parity without test evidence; distinguish verified behavior from assumptions.
