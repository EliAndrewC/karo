# 534 T32: where the quick check's 105 s went, and what the mend gains (2027-01-02)

## The cause

- Of `make quick`'s 105 s in the practice run, 103 s were `check house-style-delta` against `main` (the practice clone's `tool-usage.jsonl`, 2027-01-01T21:24:50Z to 21:26:33Z).
- The same check again on that clone, with a `git` that times itself, at a load of 37 to 41: 46.3 s, of which `git diff -U0` of 45 MB 18.5 s and 10 `git grep` of the whole base 23.0 s, one for
  each line that holds a British word.
- One `git grep` for seven lines at once: 4.3 to 4.7 s. For one line: 6.0 to 9.5 s.
- Every other command of `_doc-checks` was timed alone in this tree against `main`: `md-size` 12.3 s (git's pairing of renamed files 5.4 s, about 58 `git show` 1.7 s), `process-idents` 4.4 to 10 s, the
  rest at or under 1.4 s.

## After

The parts of `house-style-delta`, each alone, in this tree against `main` (7,400 files there, 79 MB; 10 files hold a listed word, 1.1 MB):

| | before | now |
|---|---|---|
| git's diff | 45 MB, 4.5 s | the 10 files alone, 0.3 MB, 0.1 s |
| git's list of changed files | none | 0.1 s |
| searches of the base | one a line with a word, 2.3 s each in the practice clone | one for all lines, none where no line is left |
| search for words, optimized build, over the same 81 MB | 2.2 to 9.7 s, each word against all 44 | 0.9 to 3.5 s, cut by bytes, each word against those of its first letter |

The times of a row were taken by turns at a load of 45 to 84 on 22 cores, which swings each of them (`words.rs`, three rounds). In each round the byte-wise search was the shortest and found the same 81 words.

**What was found on the way.** The first form of the mend read each changed file by characters. Built without optimization, as a builder's tree builds it, that check took MORE processor time than the old one
(38 s against 22, one pair, `pair.sh`; 24 to 34 s against the shipped optimized old one's 7 to 14), since it reads 79 MB where the old one read 45. So the search was rewritten byte-wise. The whole check was
not timed after that.

`md-size` in the same pair: 4.2 s of processor before, 1.4 s now; on the three turns against the optimized old program, 1.1 to 3.8 s there and 1.9 to 6.2 s here, unoptimized. Both said the same.

`process-idents`: a form that tried the id pattern only on lines that can hold an id was written and TAKEN OUT: unoptimized it was no faster (45 s against 29 of processor, one pair, the old program of an
older commit), and its gain in the shipped build could not be shown. It stays as it was, 4 to 13 s of processor.

## Not known

- Not timed: the whole `make quick` in the shipped build, as a builder's tree builds no optimized program and the load was 45 to 84. 534 T34, the third practice run, reads it.
- Whether it reaches 5 s: `process-idents` alone may take that long.

## The kept reds

Counted by the tests of `rust/gate/crates/rustc/src/rustc/tests/cover.rs` and `lint_wide.rs`: a try that finds a gap runs the crate's tests twice, tells what both left, and a second try over the same binary
starts no test, where it ran them once more; an edit taken back finds the red it had.
In the practice run that second run was 212 s of tests over 62 crates (`measurements/2027-01-01/t25-practice-run/results.md`). It is made in the first try now: what a first try gains in length is those
crates' tests and reports, run side by side, and was not timed.

One run alone would keep false reds: in that practice run `rustc/alive.rs` 137 and 182 and `rustc.rs` 899 and 900 were missed in leg 4 and reached in leg 5, over unmoved code
(`/karo/.git/karo-static-failed/20270101T214217.846500886Z-5-p2551143.log` and `20270101T214518.240428975Z-5-p2819417.log`).
