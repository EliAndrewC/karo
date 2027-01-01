# The lines no test reaches, over every crate, and how long each crate's tests take under coverage (F538.T15, 2026-12-31)

**Method**: `make rust-recheck STEP=cover` in tree b2 at 90b6e0fea4c, 19:38 to 20:21 ET, the machine's load 30 to 66 on 22 processors. First the
56 crates of S3324's `left.txt`, with `core` and `lane_flow`; then, with the mends below, the 34 that were not yet asked or gave no count;
last `held_git` and `programs/rest`. `owed.txt` joins the three. `times.tsv` holds each crate's time in the crowded run, five crates at once,
and, for the 16 slowest but `lane_flow`, `held_git` and the crate `rust/guard`, run one after another by themselves.

**Still owed: 2,924 lines, 61 crates.** S3324 left 2,686 in 56. What is new:

- lines that tasks handed in since the count of S3324 added without tests, the most in `lane_dispatch` (140 to 222), `measure_usage` (50 to 93) and
  `programs/measure` (21 to 60);
- 57 lines in 5 crates of no piece: `process_review` 25, `check_rounds` 18, `step_times` 6, `task` 3, and `core`'s 5 that piece 1 named already.
  The first four were added to pieces 9, 13, 1 and 1.

The crate `lane_flow` gave no count: one of its tests failed in both full runs (F538.T20). S3324 had it clean.

**What the run cost**: 522 s of building and 326 s of tests for the first 58 crates. `lane_flow` was the last 165 s of it by itself, 169 s of tests.

**Slow crates.** The bar is 15 s of tests for a crate alone (GUESS: about a fifth of the 83 s a piece should take).

| crate | among others, s | alone, s | piece | what was done |
|---|---|---|---|---|
| `lane_flow` | 169 | not read | none | its own task stands: S3425 |
| `lane_watch` | 12.6 | 29.0 | 4 | F538.T18 |
| `lane_snapshot` | 96.5 | 25.0 | 10 | F538.T17 |
| `command_rules` | 19.3 | 18.9 | 2 | F538.T19 |
| `builders` | 29.2 | 13.6 | 1 | under the bar |
| `held_git` | 25.8 | 12.8, beside one other | 8 | under the bar |
| `task_tree` | 55.8 | 12.2 | 11 | under the bar |
| `checks` | 18.7 | 10.6 | 5 | under the bar |

The rest took under 9 s alone, or under 12 s in the crowd. So a crate that looks slow among many is often only crowded: `task_add` took 43.5 s there and
5.5 s alone, `task_brief` 29.0 and 3.6.

**Crates whose tests were red, on staging, before any line was counted**: all four mended in F538.T15 but the last, which is filed.

| crate | why |
|---|---|
| `arbiter` | did not compile: S3324 had deleted a test helper of `core` that only this crate used |
| `programs/rest` | S3351 changed what `make-docs` answers in a folder with no Makefile, and the test asked the old answer |
| `held_git` | a test asked git for commits since `@1`, which git reads as the first day of this month: red on the first of each month |
| `lane_flow` | a test took the `STEP` of the coverage command for its own (S3401 made it a knob); another fails by chance in full runs |

**What it does not show**: each crowded time is one reading, and so is each time alone; `lane_watch`'s two differ by more than twice, the wrong way round.
