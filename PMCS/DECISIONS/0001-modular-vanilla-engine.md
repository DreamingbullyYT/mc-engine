# ADR 0001 — Modular vanilla engine with parity gates

- Date: 2026-11-20
- Status: Accepted

## Context
The engine should combine useful engineering lessons from independent Rust Minecraft projects, while remaining independently implemented, easy to debug, Android-first, and behaviorally faithful to Java Edition 26.3. A monolithic implementation makes bug isolation and parity verification harder; premature crate splitting can add unnecessary build and API overhead.

## Decision
- Use a modular monolith initially, with clear subsystem boundaries and dependency direction.
- Split into Cargo workspace crates only when tests, platform builds, compile isolation, or dependency control show a concrete benefit.
- Study source projects and use code selectively only after exact file/commit, license, provenance, dependency, and project-license compatibility checks.
- Maintain explicit evidence and regression tests for observable vanilla behavior; distinguish verified facts from hypotheses.
- Prefer deterministic, explicit world mutation events and read-only consumer access for world-state boundaries.
- Renderer/platform code cannot own or change gameplay state.
- Correctness first; optimize only with profiling and parity tests.
- Preserve existing public function signatures, contracts, hooks/events, callback order, state transitions, data formats, and observable behavior during cleanup or code-size reduction. Shorten code only through clear, tested, behavior-preserving internal refactors; never minify or trade readability for line count.
- Select complementary strengths from Oxidecraft, MCRS, SteelMC, NEWorld, Minerust, PommeMC/Client, mcre-engine, Hyperion, and RustCraftMC as independent design inputs, while checking lineage so forks such as RustMC are not miscounted as independent evidence.
- Keep a modular monolith until a module boundary proves its value; later crate splits must reduce coupling or improve tests/build isolation rather than merely increase module count.

## Consequences
- Subsystems can be replaced and tested without rewriting unrelated code.
- We can learn from multiple independent projects without combining entire codebases.
- Source-code reuse has a review/attribution cost and is tracked per component.
- Project licensing remains unresolved; no GPL code reuse or external distribution is approved by this decision.
- The first world model is intentionally minimal and sparse. Its storage layout is internal and is not yet asserted to match vanilla's implementation or serialized format.

## Related documents
- `PMCS/ENGINE_INTEGRATION_STRATEGY.md`
- `PMCS/REFERENCE_PROJECT_AUDIT.md`
- `PMCS/ARCHITECTURE.md`
- `PMCS/REVERSE_ENGINEERING.md`

## Private-use clarification
The repository is a private personal project with no intent to share or distribute it. Engineering choices should prioritize the owner's own Android/Linux use and avoid release/packaging work unless requested. This does not waive third-party license terms: exact file-level license, notices, provenance, and restrictions must still be checked before reuse. Private use must not be assumed to be permitted by a noncommercial/source-available license without checking its terms.
