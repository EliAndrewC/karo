# Six files past the 1,000-line bar split, before and after (2027-01-02, 534 T26)

Method: `karo-gate.sh check file-scale .` for the list; `make look-script SCRIPT=<this folder>/splits.sh ARGS=2027-01-02`; the lines of each old file, sorted,
less blank, `use` and `mod` lines and `pub(super)`, beside those of its parts by `diff`. Lines are of before the hand-in's format.

| file | lines before | after | its new parts |
|---|---|---|---|
| `ttt/story.rs` | 1,116 | 620 | `story/stretch.rs` 279, `story/rows.rs` 250 |
| `model_trial/tests.rs` | 1,116 | 645 | `tests/prepare.rs` 189, `tests/runs.rs` 297 |
| `tree_walk` `tree.rs` | 1,053 | 548 | `tree/env.rs` 301, `tree/known.rs` 72, `tree/file_tools.rs` 167 |
| `builder_confine_hooks/tests.rs` | 1,046 | 690 | `tests/scratch.rs` 129, `tests/plan.rs` 160, `tests/background.rs` 86 |
| `planhold/tests.rs` | 1,039 | 672 | `tests/places.rs` 170, `tests/trees.rs` 214 |
| `builder_queue/policy.rs` | 1,018 | 483 | `policy/record.rs` 228, `policy/gather.rs` 336 |

- Source files past the bar: 7 before, 1 after: `rustc.rs`, 1,049 lines, open in 536 T13's tree and filed as 534 T43.
- Tests in the six places: 654 before, 654 after. Commits on the new parts: 0.
- The `diff` shows the parts' headers, one `Asserts` line added, and import lines; no other line differs.
- The code citing three decisions moved out of `policy.rs` and the plan reads' and background runs' tests out of `builder_confine_hooks/tests.rs`, so 52 entries of
  `untested_by_design` in four decisions named no test owed a rule, and `check process-idents` had them taken out.
