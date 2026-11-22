# Code from Horizon

`crates/horizon-{core,assets,world,threads,guest-stack}` are unmodified copies from https://github.com/horizon-rust/horizon (main at 4e25c24d, licence LGPL-3.0-or-later). `src/stitch.rs` is `crates/horizon-client-render/src/gfx/pack_atlas/stitch.rs` with `pub(super)` changed to `pub`. These five crates have no dependency on Horizon's modding crates. Distributing a binary that contains them carries LGPL obligations (see PMCS/DECISIONS/0003). Private use is unaffected.
