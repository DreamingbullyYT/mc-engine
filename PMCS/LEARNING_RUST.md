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

### Demonstrated in conversation

- Variables with `let` and mutable variables with `mut`.
- Basic numeric types: `i32`, `u32`, `f32`; choosing floating point for coordinates.
- Function declarations and calls (`fn`).
- Function parameters and passing values to functions.
- Return types (`-> T`) and implicit return of the final expression without a semicolon.
- The difference between an expression and a statement ending in `;`.
- `if`, `else if`, `else`, comparison operators `>` and `==`.
- `bool` values and a function returning `true` / `false`.

These are demonstrated concepts, not yet verified by the user writing and compiling a standalone program.

### Next concepts

- Boolean operators `&&`, `||`, `!` (currently being introduced).
- `match`, loops, and `Vec`.
- Writing and running a tiny Rust program on Android.
- Adding a small unit test.

Do not mark setup or compilation exercises complete until the user actually runs them.
