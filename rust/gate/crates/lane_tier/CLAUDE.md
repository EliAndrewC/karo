# `rust/gate/crates/lane_tier/` - promotion, `staging` to `develop`

The correctness tier: a snapshot of `staging` checked, and `develop` moved to it. Read `snapshot.rs`'s head comment first, and for a red
`snapshot/red.rs`'s. The status line calls this stage promotion.

| crate | look here when | builds on |
|---|---|---|
| `lane_tier` | `develop` does not move, or a red promotion waits for its builder | `Cargo.toml` |
|  | `snapshot.rs`: the step, from the snapshot to the move; `snapshot/first.rs` a blocking hand-in put first; `rest.rs` a poll skipped where nothing moved |  |
|  | `snapshot/order.rs`: which checks go first, and which can compile; `early.rs` a quick one's failure told, and the run it ends; `questions.rs` what the runner asks before any check |  |
|  | `develop_fix.rs`: `make develop-fix`, a fix of what stops promotion put onto `develop` at once; `develop_fix/stopped.rs`: what the log must show first; `snapshot/skipped.rs`: the check it skipped, run after |  |
|  | `promotion_fix.rs`: `make promotion-fix`, a red promotion mended whole in one tree, checked there and put onto `develop` |  |
|  | `promotion_fix/staging.rs`: the last step of `make promotion-fix`, `develop` taken back into `staging` and its conflict left to the builder |  |
|  | `mend.rs`: `make promotion-mend`, a mend of a red promotion answered for and owed until a batch passes with it |  |
|  | `snapshot/again.rs`: a test that failed and passed when run again alone, filed as a task; `git_tests.rs` a crate with too many tests on the real git, filed; `ruled.rs` what a check found that holds nobody, filed; `asked.rs` a test that failed twice, asked of `develop` in a second tree while the run goes on, and once more of the batch |  |
|  | `snapshot/untested.rs`: a batch promoted with its Rust tests not run, owed to the session and tested by the next |  |
|  | `snapshot/reverts.rs`: a snapshot refused because it undoes what `develop` holds; `closes.rs` because it closes a feature that owes its report |  |
|  | `snapshot/promoted.rs`, `kept.rs`: the line a move writes, and a green that could not be moved to; `direct.rs` a blocking task put straight onto `main` |  |
|  | `snapshot/review.rs`: the tier review, where `review-tier` is `staged-to-develop` |  |
|  | `snapshot/whole.rs`: a red given whole to one builder, and no snapshot while its repair is open |  |
|  | `snapshot/red.rs`: what a red snapshot is red in, by its run's Phase lines (`red/red_lines.rs`) and output; nothing here searches for the change at fault |  |
|  | `tiers.rs`: `make tiers`; `tiers/off_staging.rs` the settings that differ from `staging`'s; the knobs are read in the guard's `karo_lane::tiers` |  |
