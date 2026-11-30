# Learning Rust Alongside Weft

The user is a complete beginner in conventional programming and has experience with vibecoding. Teach through small practical steps in the real project, without assuming prior terminology.

## Teaching rules

- Explain what a change does before asking the user to edit it.
- Introduce one new concept at a time and define jargon plainly.
- Prefer tiny exercises with visible outcomes over long theory.
- Ask the user to predict behavior, then run the code and compare.
- When fixing errors, explain the compiler message and the reason for the fix.
- Do not silently rewrite all user attempts; preserve learning opportunities.
- Increase task difficulty gradually and celebrate independent debugging.

## Sequence

1. Setup: Rust toolchain, Cargo, editor/terminal, `cargo run`, `cargo check`, `cargo test`.
2. Basics: variables, mutability, numbers, strings, booleans, functions, if/match, loops.
3. Collections and types: Vec, HashMap, structs, enums, modules.
4. Ownership: moves, borrowing, references, slices, lifetimes (introduced gently).
5. Error handling: Option, Result, ?, panic vs recoverable errors.
6. Project structure: crates, Cargo.toml, dependencies, tests, documentation.
7. Engine practice: small isolated fixes, math helpers, input mapping, asset metadata, tests.
8. Systems work: rendering data flow, scene/component model, concurrency, profiling.

## First exercises

- Change a constant and predict the output.
- Write a function that converts degrees to radians.
- Add a small unit test for that function.
- Read one compiler error and explain it in the user's own words.
- Make a tiny change to a non-critical engine subsystem only after the baseline builds.

## Progress tracking

Record completed topics and exercises here. Do not mark a topic complete based only on reading; the user should demonstrate it in a small exercise.
