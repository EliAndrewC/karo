# 534 T21: lint one pass at a time against three at once, 8 and 24 crates, 2027-01-01

**Answer**: three at once is faster for the batch of 24 crates and not for 8. Lint now goes three at once where 24 or more crates are owed (`MANY` in
`rust/gate/crates/rustc/src/rustc/lint/wide.rs`).

## How

`trial.sh` beside this, in pool tree b3 on `develop` of 2027-01-01, other builders at work on 22 processors. It ran `rust lint --crate ... --wide` through a
make target made for the trial and not committed, with `KARO_LINT_WIDE` 0 or 3, `KARO_RUST_FRESH=1` (no kept green stands) and every named crate's
`src/*.rs` touched. Wall by `date`, processor seconds by `/usr/bin/time`, load by `/proc/loadavg` at the start and end. Rows: `rows.tsv`. Its two rows of 2
crates only tried that the script works (the first was refused before it ran). The one-at-a-time arm here was not on the critical path, as a builder's run is
not; validation's is, and holds one place for the whole lint.

## Figures

| crates | width 0, wall s | width 3, wall s | middle 0 / 3 | processor s (user and system), 0 / 3 |
|---|---|---|---|---|
| 24 | 822, 335, 453 | 590 (first, cold places), 295, 287 | 453 / 295 | 708, 294, 304 / 1,619, 551, 537 |
| 8 | 72, 49 | 123 (first on these 8), 53 | 61 / 88 | 54, 47 / 218, 112 |

- 24 crates, in pairs as run: 590 against 822, 295 against 335, 287 against 453. Load at the starts: 39 and 37, 28 and 28, 50 and 56; each pair's second
  side ran under another load, and the third pair's three-at-once side under the higher one for much of its run.
- 8 crates: 123 against 72, 53 against 49.
- The 24-crate runs ended red (two crates with lint faults on `develop`), the 8-crate runs green.
- The places take about 0.95 GiB of disk each under the tree's target directory.

## Not measured

A batch between 9 and 23 crates (the threshold there is a GUESS), 52 crates, a quiet machine, and the one-at-a-time arm on the critical path.
