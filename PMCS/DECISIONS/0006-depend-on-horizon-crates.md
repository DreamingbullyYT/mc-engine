# 0006 — Depend on unmodified mod-free Horizon crates

Date: 2026-11-22 · Status: ACCEPTED (user, 2026-11-22: continue, make it exactly like vanilla Minecraft)

Horizon's light engine and mesher are written against horizon-world's Chunk, BlockRegistry and BlockFacts, so exact vanilla behaviour means adopting that data model, not copying single files. horizon-world, horizon-core, horizon-assets, horizon-threads and horizon-guest-stack have no dependency on the modding crates (checked from Cargo.toml, 2026-11-22) and compile as is. They are copied unmodified (LGPL-3.0-or-later, see decision 0003) so a later sync with upstream is a plain copy. Supersedes the per-file vendoring in 0003 for these crates.
