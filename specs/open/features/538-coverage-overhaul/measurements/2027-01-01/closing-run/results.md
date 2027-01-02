# The closing coverage run, and what each piece took (F538.T16, 2027-01-01)

**None of the 2,924 listed lines is untested now.** The run found three still untested, and F538.T16 mended them. Beside them 89 lines that
code landed since the list, or that it did not hold, have no test: F538.T53.

## The run

**Method**: `make rust-recheck STEP=cover` once over the 61 crates of `../../2026-12-31/still-owed/owed.txt`, in tree b2 at eb34105af98, 2027-01-02T04:06Z to 04:10Z: 179 s of
building, 48 s of tests, where the run of 2026-12-31 took 522 and 326 s for its first 58 crates. `unreached.txt` holds every line it listed: 106 in 16 crates.
`listed.py` carries each back through the changes since 9dd436a99f8, the commit that holds the list, and looks it up there.

| the 106 lines | lines |
|---|---|
| on the list by number | 0 |
| a listed line in other words: a test's `panic!` arm, `land_carry` 2, `queue` 1 | 3 |
| `rustc`, three of whose tests were red | 14 |
| newer than the list, or there and not on it (4 lines) | 89 |

- **The three** had been rewritten by F538.T05 and T48 from `panic!("..")` to `panic!()`, which no passing run reaches either. By number alone they look new. They were found by asking, of each change that
  holds an unreached line, whether it replaced a listed one. Each is now one assertion.
- **`rustc`**: the run was given `COVER_OK=`, and that crate's tests read the variable from the process, so the words passed the very runs three tests expect to be held. They now read their own.
- **The second run**, over `rustc`, `land_carry` and `queue` after the mends, `COVER_OK=` given again: the first two clean, `queue` with its two newer lines. The other 58 crates were not run again: none of their code changed.

**What it does not show**: whether a test would notice a listed line going wrong; a coverage run sees only that it ran. The crates not on the list were not run.

## The minutes of each piece

**Method**: `make task-time-turns-and-tokens SINCE=36h F=538`, "min held up", read 2027-01-02T04:08Z. The usage log holds no figures of T51 and T52: theirs are the clock from the tree taken to the
hand-in, in the pool's log. T06 and T13 each left listed lines to a further task, added here. Coverage runs: `cover-runs.jsonl`, and `shape.md` for T02. The expected minutes are `shape.md`'s;
`*` is the general 1.4 for 206 lines in 3 crates, since none were worked out for a piece of the rollout. GHz: the sampler's mean while the piece was held; for T01, T02, T08 and T09, `shape.md`.

| piece | lines | crates | expected | minutes | left to another task | in all | a 100 lines | of S3324's 101 | coverage runs | GHz |
|---|---|---|---|---|---|---|---|---|---|---|
| S3324 (trial 1) | 271 | 17 | 1.4 | 100.5 | - | 100.5 | 37.1 | 100% | - | not read |
| T01 (trial 2) | 216 | 6 | 1.6 | 78.0 | - | 78.0 | 36.1 | 78% | - | 0.55 |
| T02 (trial 3) | 211 | 4 | 1.7 | 27.1 | - | 27.1 | 12.8 | 27% | 19 | 1.3 |
| T03 | 289 | 3 | 1.4 * | 51.4 | - | 51.4 | 17.8 | 51% | 16 | 1.0 |
| T04 | 249 | 4 | 1.4 * | 25.5 | - | 25.5 | 10.2 | 25% | 12 | 1.0 |
| T05 | 231 | 4 | 1.4 * | 20.5 | - | 20.5 | 8.9 | 20% | 13 | 1.1 |
| T06 | 209 | 5 | 1.4 * | 9.9 | T48 14.3, T52 7.8 | 32.0 | 15.3 | 32% | 7 + 16 | 1.1 to 1.4 |
| T07 | 243 | 5 | 1.4 * | 27.2 | - | 27.2 | 11.2 | 27% | 12 | 1.3 |
| T08 (trial 4) | 210 | 5 | 1.9 | 66.2 | - | 66.2 | 31.5 | 66% | 9 | 0.86 |
| T09 (trial 5) | 227 | 5 | 1.9 | 69.4 | - | 69.4 | 30.6 | 69% | 12 | 0.82 |
| T10 (trial 6) | 204 | 5 | 1.8 | 26.2 | - | 26.2 | 12.8 | 26% | 15 | 0.87 |
| T11 | 203 | 4 | 1.4 * | 16.1 | - | 16.1 | 7.9 | 16% | 15 | 1.3 |
| T12 | 212 | 5 | 1.4 * | 6.3 | - | 6.3 | 3.0 | 6% | 7 | 1.4 |
| T13 | 220 | 6 | 1.4 * | 9.2 | T51 14.1 | 23.3 | 10.6 | 23% | 9 + 5 | 1.3 |

- **All 13**: 469 minutes for 2,924 lines, where S3324's pace would have taken 1,084. The middle piece took 27.
- **The eight of the rollout** (T03 to T07, T11 to T13): 202 minutes for 1,856 lines, 10.9 a 100 lines. The five trials took 25.0 and S3324 37.1. So a line cost 3.4 times less than in S3324, and a piece 25 minutes at the mean.
- **None met its expected time.** The nearest, T12, took 6.3 minutes, over 4 times it; the middle piece, T02, 16 times. The GM's ten minutes were met by T12 alone, the five by none.
- **Coverage runs** stayed at 7 to 23 a piece, where one or two were hoped for.
- **How much the mends gained is not settled by this.** The last pieces ran beside 2 to 4 trees at 1.1 to 1.4 GHz, trials 4 to 6 at 0.82 to 0.87, T10 beside 8 trees. T02, at 1.3 GHz, took 12.8 minutes a 100 lines
  before the later mends. The pieces differ too: lines that share a test are cheaper.
- **Beside the pieces**, lines that came in after a list was read took six tasks more, T31, T39, T43, T46, T47 and T50: 67 minutes. T53 is the next.
