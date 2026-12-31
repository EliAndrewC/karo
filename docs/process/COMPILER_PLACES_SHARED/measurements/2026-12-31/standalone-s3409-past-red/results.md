# Builds made a crate at a time after a red joined build (S3409, read 2026-12-31 at 23:35 UTC)

By `make look-script SCRIPT=<this folder>/after_red.py ARGS=<since>`, over the Phase lines of every feature's event log.

| since (UTC) | red joined coverage builds | crates built alone after one | green joined test builds | crates compiled again after one |
|---|---|---|---|---|
| 2026-12-24 | 8 | 35, 341 s | 5282 | 231 |
| 2026-12-30 | 7 | 35, 341 s | 719 | 0 |
| 2026-12-31 | 7 | 35, 341 s | 391 | 0 |

- A run's first one-crate coverage build after its red group is left out of the second count: from S3409 on it can be the line of the build
  that went on. So before S3409 the count is up to one a red group too low.
- What made the 231 of the older days compile again was not looked for: none since 2026-12-30.

Cargo 1.87.0 on a toy workspace of five crates (2026-12-31): `cargo test --no-run --keep-going` is refused as an unknown argument;
`--no-fail-fast` with `--no-run` stops at the first crate that fails; `cargo build --tests --keep-going` builds every other crate. With
settings under `[profile.test]`, `cargo build --tests` compiles every crate a second time after `cargo test --no-run --tests`; with
`--profile test` it compiles none.

The mended test build in its first form, one joined call that goes on by itself, with `places` broken on purpose and a library under all three crates changed (2026-12-31, 23:33
UTC): the joined build of `round_marks`, `places` and `diffrun` was red after 11.6 s; the own builds of the two others then took 0.2 s each
and compiled nothing.

The form handed in, a first call as before and a second that goes on, with `places` and `diffrun` both broken (2026-12-31, 23:39 UTC): the
first was red after 2.2 s and named both errors; the second took 0.8 s.
