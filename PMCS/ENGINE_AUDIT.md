# Initial Engine Architecture Audit

Updated: 2026-12-01

## Scope and evidence

This is a source-level audit of the imported Weft snapshot. It is not a build report. The findings below are based on the current files in `engine/` and should be refined after the pinned upstream workspace has a reproducible CI build.

## Findings

### 1. Backend-neutral rendering is the clearest reusable boundary

Evidence:
- `engine/crates/render/src/lib.rs` describes itself as a backend-neutral rendering interface.
- Vulkan and wgpu are separate workspace backends.
- The render crate exposes backend-facing handles and command abstractions without owning the game's world model.

Assessment: retain this boundary and build general scene rendering above it. Do not assume every Android device supports every backend equally; capability selection and fallback still need validation.

### 2. The current application loop is game-specific

Evidence:
- `engine/crates/engine/src/app.rs` directly wires together `Client`, `Server`, `WorldMeta`, game screens, HUD, mods and game settings.
- The public `run` API and options are shaped around starting/joining a game world.

Assessment: this is not yet a neutral engine application shell. Avoid turning this file into the universal editor/lab application. A future general project/runtime entry point should be introduced at a separate boundary, after the baseline builds.

### 3. World storage and rendering assume voxels

Evidence:
- `engine/crates/engine/src/world/cube.rs` stores a fixed 16×16×16 block cube with a palette.
- `engine/crates/engine/src/world/mod.rs` exposes block/cube helpers and game concepts such as poses and game modes.
- `engine/crates/engine/src/gpu_layout.rs` includes packed block-face, terrain and distant-terrain GPU layouts.
- `engine/crates/engine/src/client/world_render.rs` and `client/terrain*.rs` are part of the voxel-oriented client renderer.

Assessment: keep these systems as a voxel feature/module. Do not force general 2D/3D scenes into the 16³ cube model.

### 4. Physics is currently coupled to block gameplay

Evidence:
- `engine/crates/engine/src/physics.rs` documents AABB movement against block collision boxes, solid bodies, riding bodies and voxel raycasts.
- It imports game `Content` and world placement `CellLayout` / `Part`.

Assessment: some math and collision primitives may be reusable, but the current physics entry points are not a clean general physics API. Introduce a separate interface only after identifying the reusable lower-level primitives and writing parity tests for existing gameplay.

### 5. Content registries and ABI include game-domain concepts

Evidence:
- `components.rs` defines content kinds for blocks, items, entities, biomes and dimensions.
- `registry.rs` is documented as gameplay registries and includes block/item/entity-related concepts.
- `weft_abi` exposes `BlockPos`, block directions and other game-oriented data alongside general vector types.

Assessment: preserve ABI compatibility for the imported game/mod ecosystem. A general scene/entity/component model should be added alongside it first, rather than redefining existing ABI structures in place.

## Recommended sequence

1. Reproduce the pinned upstream build on CI and record exact toolchain/platform requirements.
2. Keep the existing voxel game path intact while adding tests around any reusable math or render behavior.
3. Prove a tiny general-purpose scene rendered through `weft_render`, without depending on `world::Cube`, `Content`, block registries or the game client/server.
4. Use that vertical slice to decide the smallest new core/scene API boundary.
5. Only then split or feature-gate voxel-specific systems. Avoid a large speculative rewrite.

## Explicit non-claims

- No successful workspace build is established by this audit.
- No Android APK or device test is established.
- No performance comparison with Godot is established.
- The source-level observations do not establish which individual modules can be extracted without further dependency analysis.


## CI attempt observed on 2026-12-01

The `Weft engine simulation` workflow was triggered by pushes to `main`. Run #6 (head commit `7ec9cc445a05a808009aa7f9f8c15c24d696f91c`) completed with conclusion `failure` in roughly two seconds. Its only job, `Linux workspace check`, had no executed steps and no assigned runner (`runner_id: 0`); the job-step endpoint returned an empty list and the log download was unavailable. Earlier runs #1 and #3–#5 show the same fast failure pattern; run #2 was cancelled by concurrency.

This does **not** establish a Rust compilation failure: Cargo was not shown to have started. The exact GitHub-hosted runner/setup failure reason is not exposed by the available run/job data. Keep M1 build reproduction unchecked until a run executes the Cargo steps and produces a real result. The workflow path filter now excludes PMCS-only documentation commits so documentation edits do not repeatedly trigger a build attempt.


A follow-up run (#7, head commit `6eb21759b773902cb5f405cd036519da56fefeb7`) was triggered by the workflow-only change and also failed before any steps were exposed. Its job response had `steps: null` and `logs_url: null`. This confirms the problem is not caused only by PMCS path-triggered runs; the runner/setup issue remains unresolved.

## CI retry observed on 2026-12-01

The failed Linux workspace job from run #7 was re-run as attempt 2. GitHub accepted the retry, but the new job (ID `142252453484`) again completed with `failure` and exposed no steps or log URL. This reproduces the same pre-run failure on a retry; it still does not identify whether the cause is billing/quota, repository/account Actions policy, or GitHub runner provisioning. No Cargo command is shown to have executed.

The GitHub connector available during this audit does not expose the repository Actions settings or the check-run annotation needed to read the backend rejection reason. Do not change Rust source or keep editing runner labels based on this evidence. Next diagnostic should be performed in GitHub's UI: inspect the failed run's top-level annotations, then check account Billing/Usage for Actions minutes and spending limits, and Settings → Actions → General to confirm hosted runners are allowed. If those are clean and the annotation gives no reason, send GitHub Support the run URL and job ID above.

## Rendering boundary — deeper inspection (2026-12-01)

The `weft_render` crate is a useful low-level boundary, but it is not yet a general-purpose scene API.

Evidence from `engine/crates/render/src/lib.rs`:
- `Backend` abstracts buffer/texture/pipeline creation, frame begin/end, resize/surface lifecycle, capture and optional GPU timings.
- `CommandList` stores backend-neutral `Cmd` values and push-constant bytes. Commands include render passes, pipeline binding, buffer binding, direct/indirect draws, compute dispatch, barriers and depth readback.
- `Target::Texture` and `TextureDesc::render_target` provide the basis for off-screen rendering; `Backend::request_capture` / `take_capture` provide a debug/readback path.
- Both Vulkan and wgpu implement this interface in separate backend crates.

Limitations to preserve in the design:
- The API is deliberately low-level: it has no scene graph, camera abstraction, mesh/material asset model, sprite batching, 2D layout, or general entity/component model.
- It still expects a window/display handle when constructing a backend; a future headless/off-screen backend or test harness may be needed for automated scene tests.
- The shared WGSL prelude declares a bindless texture array of 65,536 entries. Device limits, descriptor-indexing support and fallback behavior must be validated on Android devices rather than assumed.
- `weft_render` depends on `weft_noise` only for `weft_noise::fnv` in `shader.rs`, where it hashes WGSL source for a cache key. The noise crate otherwise contains world/terrain-oriented fixed-point noise and per-column cache code. This is a small but concrete layering leak: after baseline verification, move the generic hash into a neutral utility module/crate or give the render crate a local tested hash helper, then remove the terrain-noise dependency.

Recommended first vertical slice (still not implemented): create the smallest independent scene/draw example that uses `weft_render` directly, creates one pipeline and a simple buffer/texture, and draws a triangle or quad without importing `weft_engine`, `Content`, `WorldMeta`, `world::Cube` or block registries. Prefer an off-screen target/capture test where the backend permits it. This will test the real reusable boundary before any large refactor.

## Toolchain sanity check (2026-12-01)

The workspace manifest declares `rust-version = "1.95"` and the CI installs the `stable` channel. The current stable release is Rust 1.100.1 (2026-11-27), so the workflow's selected channel is newer than the declared minimum. This does not explain the observed job failure because no runner was allocated and no toolchain-install step ran. Once CI starts executing, record the exact `rustc --version` and `cargo --version` in the build log for reproducibility.

## Backend-neutral render unit tests added (2026-12-01)

Added CPU-only unit tests in `engine/crates/render/src/lib.rs` for:
- `Slab`: removed slots are reused without losing other entries.
- `CommandList::append`: push-constant byte offsets are rebased and the source list is drained.
- `count_draws`: indirect-count records are compacted with the expected byte offsets, and scanning stops at `EndPass`.

These tests do not create a GPU device or window, so they are suitable as a first low-risk validation layer for the renderer's backend-neutral helpers. They have been committed to `main`, but are **not yet verified by a completed test run**.

## CI update (2026-12-01)

The push-triggered workflow for run #9 (commit `55ed300f01625b507691b4007b2363dc47e4e92e`) has now successfully allocated a runner and started executing steps: job setup and checkout completed, and Linux native dependency installation was in progress when checked. This is the first observed run in this sequence to get past the previous pre-run runner-allocation failure. A follow-up run #10 for the corrected current `main` commit `c892a8b940431aed7126471e3c9b3c22db23ce76` was queued at the time of inspection.

This is evidence that automatic push-triggered Actions can now start; it is **not yet evidence that Cargo metadata, compilation, or the new tests pass**. Keep M1 unchecked until the corrected commit's run completes successfully.

## First runner-backed Cargo result (2026-12-01)

Run #10 (commit `c892a8b940431aed7126471e3c9b3c22db23ce76`) successfully allocated a GitHub-hosted Ubuntu runner, checked out the repository, installed native Linux dependencies, installed Rust `1.100.1`, and restored the Cargo cache. The first actual Cargo command, `cargo metadata --locked --format-version 1`, failed with:

```text
error: cannot update the lock file .../engine/Cargo.lock because --locked was passed to prevent this
```

Therefore the first confirmed build blocker is **lockfile drift**: the committed `engine/Cargo.lock` needs to be regenerated from the current workspace manifests. The `cargo check` step was skipped, so no Rust source compilation result exists yet.

For diagnosis, the workflow was temporarily changed to run metadata and workspace checking without `--locked`, and to print the generated lockfile diff. Once the resulting lockfile change is captured and committed, restore `--locked` for both commands. This temporary diagnostic workflow is not the final reproducible-CI configuration.

Run #12 (commit `ca29e6b63b83344c3c34e5982fc631d47fed477e`) is currently executing the metadata step successfully and has moved on to `cargo check --workspace --all-targets`. Its final result and lockfile diff have not yet been collected. M1 remains incomplete.

## Lockfile and missing upstream font assets resolved (2026-12-01)

Run #12 reached the actual workspace check after metadata validation. Cargo regenerated the lockfile without `--locked`; the diff removed only lock entries for excluded upstream game/app/mod packages (including `base`, `base_api`, `testkit`, `testmod`, and the excluded standalone `weft` app plus dependencies no longer reachable from the narrowed workspace). The regenerated lockfile is now committed as `engine/Cargo.lock` in commit `d96d152ad19fdefdfbe406b667945ca55a4770a8`.

The same run then compiled most workspace dependencies and reached the local `weft_engine` crate, but failed because the import had omitted two upstream font assets referenced by `ui/render.rs`:
- `engine/crates/engine/assets/fonts/default.font`
- `engine/crates/engine/assets/fonts/default.png`

Both exact files have now been restored from the pinned upstream commit `a263e71763d2de7fe2fc7d650b4e548ae212d164` (font descriptor blob `f57e151cb98a0afdb79f25a8cd28ccbaa2089875`; PNG blob `b971ced6f8ed776950e25c48517e723a9f6e0b0a`) in commit `5e6796ca2ed8172ecd21d91c742de08d4689cdfc`. No substitute font or generated asset was introduced.

The workflow has been returned to reproducible locked mode: metadata and workspace checks both use `--locked`. It now also runs `cargo test -p weft_render --lib --locked` after the workspace check. The next push-triggered run is the validation of the corrected lockfile and restored assets. Until it passes, M1 remains incomplete.

## Successful Linux baseline validation (2026-12-01)

Run #15 (`713fbcdb671d20bb68d9fd5d0c9bd26de527ea6b`) completed successfully on GitHub-hosted Ubuntu x86_64 with Rust 1.100.1. All workflow steps passed, including:
- `cargo metadata --locked --format-version 1`
- `cargo check --workspace --all-targets --locked`
- `cargo test -p weft_render --lib --locked`

This confirms the selected Linux workspace baseline and the three backend-neutral renderer tests compile and pass. It does not confirm Android or other host-platform builds, APK packaging, runtime rendering, or device behavior.

A pinned-source comparison found 433/433 selected upstream workspace files present and 228/228 engine asset files present after restoring the omitted resources. The full-assets commit is `3144879d7f9504a558992a7d7ed076511f8ac742`; run #16 for that exact commit also completed successfully; locked metadata, full workspace check and renderer tests passed.

### Platform matrix

| Target | Status | Evidence |
|---|---|---|
| Linux x86_64 | PASS | Actions run #15; locked metadata, full workspace check, renderer library tests |
| Android arm64 | Not tested | No Android cross-build/APK/device result yet |
| Windows | Not tested | No Windows CI job |
| macOS | Not tested | No macOS CI job |

### Current baseline caveats

- M1 is complete for the selected pinned Linux workspace baseline only.
- M0 dependency-license verification remains open; upstream source snapshot and MPL-2.0 provenance are documented, but dependency-license audit is not complete.
- The imported engine remains game/voxel-oriented in app loop, world, physics, content registry and portions of ABI.
- `weft_render` remains a low-level rendering API, not a complete general scene/rendering layer.
- No Android APK or device test is established.


## Android shell renderer compatibility finding (2026-12-01)

The imported renderer backends cannot yet be assumed to support a small general-purpose shell on ordinary Android GPUs:

- `weft_vulkan::VulkanBackend` requires Vulkan 1.1 plus descriptor-indexing/scalar-layout extensions and features, 16-bit storage, anisotropy, indirect-first-instance, and a 65,536-entry update-after-bind sampled-image table. Its error messages explicitly describe these as what the game needs.
- `weft_wgpu::WgpuBackend` also requires texture-binding arrays, non-uniform indexing, immediates, indirect-first-instance, and a binding-array limit of at least 65,536.
- These are valid constraints for the imported game renderer, but they are excessive assumptions for a neutral Lab/Editor shell that initially only needs a clear/present path.

Therefore M2 must not blindly instantiate either existing backend for its first shell frame. The newly added `weft_android_shell` currently implements only the NativeActivity/winit lifecycle and window ownership. The next renderer step must choose a genuinely minimal presentation path or refactor backend capabilities behind explicit profiles without breaking the existing game path.

## Android cross-compilation evidence (2026-12-01)

GitHub Actions run #19, commit `55d7dc304bb0b1dc65c5b0da53921166adef1ba1`, passed the Linux workspace check and the Android arm64 workspace cross-check:
`cargo check --workspace --all-targets --target aarch64-linux-android --locked`.
This is a cross-compilation result only; it is not an APK, Vulkan runtime, or device test.
