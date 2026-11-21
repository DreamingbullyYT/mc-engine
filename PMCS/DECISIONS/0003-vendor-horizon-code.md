# 0003 — Vendor Horizon code where it keeps vanilla behaviour and shrinks our code

Date: 2026-11-21 · Status: ACCEPTED (user, 2026-11-21 16:49: take as much from Horizon as possible, remove duplicates, smallest code, 1:1 parity)

Supersedes the "do not depend on Horizon" line in PROJECT_STATE.md for code reuse. Rules:
- Vendored files live under `src/vendor/`, keep upstream logic unchanged, and start with a header naming origin file and upstream revision. Edits are limited to import paths and recorded shims.
- Horizon's licence is LGPL-3.0-or-later (workspace Cargo.toml; README says earlier MIT code stays MIT, but LICENSES/MIT.txt is absent upstream, so no file can be shown to be MIT). Treat every vendored file as LGPL.
- Private use is unaffected. A binary containing vendored code that is distributed (for example a public APK in RustDeck's GitHub release) carries LGPL obligations (notice, source of the LGPL parts, relinking). OPEN: the user must decide how to handle this before any public distribution (see LICENSE-HORIZON-NOTE.md).
- Port order and what to cut: PMCS/HORIZON_REUSE_PLAN.md.
