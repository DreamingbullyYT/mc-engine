# 0005 — Back to our own engine; take isolated pieces from Horizon

Date: 2026-11-22 · Status: ACCEPTED (user, 2026-11-22, after the findings below) · Supersedes 0004; refines 0003.

Why 0004 (fork Horizon, strip the modding API) was abandoned: Horizon's vanilla game is built on its mod vocabulary. In horizon-client, 518 non-test files use `mod_api` (hook dispatch, about 230 "is anyone listening to this hook" points, shared types such as ItemStack, Text, EntityRef, DimensionKey, BiomeColors, TextEdit). The vocabulary crate is 96k lines and is code-generated from the whole workspace (horizon-mod-api-gen). Removing it means rewriting most of the client, in many CI rounds, for an engine that would still be about 1.9M lines.

What we keep: the fork work is archived on branch `horizon-fork` (do not delete). The from-scratch engine on `main` is the product. Reuse follows PMCS/HORIZON_REUSE_PLAN.md: vendor self-contained Horizon modules under src/vendor (LGPL-3.0-or-later, see 0003), cut loader/mod coupling, keep behaviour 1:1, keep code small.
Findings worth keeping: horizon-polytone and horizon-optifine have no mod dependency; horizon-hooks has none; horizon-assets, horizon-world, horizon-core, horizon-shaders have none.
