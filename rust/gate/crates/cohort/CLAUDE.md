# `rust/gate/crates/cohort/` - the push's checks

Four commands stand beside them. The landing cohort itself is the map project's, [`rust/maps/landing`](../../../maps/landing/CLAUDE.md).
Paths are under `src/`.

| file | look here when |
|---|---|
| `push.rs` | `push-checks` and `push-gate`: what each push gate judges, and the push's checks in order (`--every` says every refusal, for the landing's first pass); the rows of the project's own work are `.settings/project/push.toml`'s |
| `sync_plan.rs` | `sync-plan`: what `scripts/sync-with-main.sh` decides - which push is refused, its route, what a stop does with the backup, what a sync-in takes -, each a function of facts the script hands over |
| `open_features.rs`, `open_features/` | `make open-features`, with the standing of the project's work budget, asked of the project |
| `close_check.rs` | `close-check`, the closing check's command line; its rules are the `reviews` crate's `closing` |
| `make_docs.rs` | `make docs`: `docs/generated/make-targets.html` from the Makefile |
