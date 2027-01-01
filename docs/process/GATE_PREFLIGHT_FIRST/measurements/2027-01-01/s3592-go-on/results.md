# What going on to the tests would spare a builder stopped on missing citations alone (2027-01-01, S3592)

`python3 -I next.py 2026-12-31T00:00:00 2027-01-01T13:00:00`, over the builders' transcripts: 2,015 runs of `make builder-checks`.

| runs | |
|---|---|
| stopped before compiling | 159 |
| of them with a citation missing | 80 |
| of them with nothing else refused | 49 |
| the next test run of the session green | 31 |
| the next test run red | 9 |

A stop's call took a median 7.8 s, and the next run began a median 8.6 s after it.

**What going on would spare.** Where the tests are green the builder makes two calls either way, one of them with the tests in it: going on only
puts the tests in the first. Where they are red, one call goes, since both faults are mended at once: at most 9 calls of some 16 s, 2.5 min in 37 hours.
It would not cost the tests a second time: a test's green is kept by the code without its comments (`verdict_key_with`,
`rust/gate/crates/rustc/src/rustc/kept.rs`; its test `a_comment_only_edit_moves_no_lint_test_or_coverage_key`), but for a file the crate's tests declare they read.

Bounds: the next test run is a `make builder-checks` or a `make rust-test`, of whatever the tree then held, so a fault written after the stop counts as one
that going on would have told: 9 is the most it could be. 9 stops had no later test run seen. What a builder cut from the output is not seen, so a stop with
another refusal cut away counts as one on citations alone. Most of the window is before S2765's word at the end of `make rust-test`.
