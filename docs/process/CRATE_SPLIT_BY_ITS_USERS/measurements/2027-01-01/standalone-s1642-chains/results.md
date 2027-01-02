# What long chains of crates cost our builds, and whether dyn Trait would shorten them (S1642, 2027-01-01)

A chain is a row of crates each built on the one before, so that the compiler cannot work on them side by side.

## The answer

- **A build from nothing loses almost nothing to chains**: about 7 s of 528 on the 8 compiler places the machine has. There is so much other work that
  the places stay full. The longest chain takes 276 s, so it would set the pace only from about 15 places on.
- **A builder's small builds do wait on them**: laid on 6 places, a week's 8,897 green builds come to 6,382 minutes, and 4,693 if no crate waited for another.
  That gap of 1,689 minutes (26%) is the most that could ever be won, and no real cut wins it: crates that use one another must wait.
  In the middle build it is 0 s, and in the slowest tenth 39 s or more.
- **Three cuts look cheap enough to try, and they are small**: together 162 of the week's 8,132 minutes (1.99%) at most. The cheapest: `karo_gate_lane_batch` builds on all of `karo_gate_lane_tier` for one function of some 40 lines. Without that, 790 of the
  week's 10,632 builds would end sooner, the middle one by 4 s: 73 of 8,132 minutes (0.90%) at most, some 10 a day. It is filed as S3789, and the other two as S3791.
- **dyn Trait where crates meet does two things, and only one is worth a trial.** Against generic code that one crate makes again from another's: no, that is 0.59% of the machine
  code in our 89 libraries. To part two crates, the lower one saying what it needs and a crate above handing it in: yes, on the two dependencies of S3791, 96 minutes a week (1.19%) at most.

## The longest chains

Seconds are each unit's lower of two builds from nothing. A library counts up to its metadata, when the crates above it may start; the test that ends the chain
counts whole.

| ends in the tests of | chain | the crates that take most of it |
|---|---|---|
| `karo_gate_lane_watch` | 276 s, 14 long | its tests 107, `karo_gate_lane_watch` 47 |
| `karo_gate_measure_usage` | 261 s, 11 long | its tests 128, `karo_gate_measure_usage` 70 |
| `karo_gate_rustc` | 236 s, 9 long | its tests 121, `karo_gate_rustc` 66 |
| `karo_gate_lane_batch` | 232 s, 18 long | its tests 63, `karo_gate_land_filing` 23 |
| `karo_gate_lane` | 229 s, 20 long | its tests 48, `karo_gate_land_filing` 23 |

- All 99 tests and programs were read, each the end of one longest chain; the middle one takes 120 s. Up to 23 libraries stand one on another.
- The long part is the last one: a crate's own tests, then the crate. All start with `karo_project`, `karo_text`, `karo_os` and, in 90 of 99, `karo_records`.
- Of 911 dependencies, dropping the best one (`karo_gate_lane_watch` on `karo_gate_lane_dispatch`) takes 15 s off the longest chain, and 0 s off the build on 6
  places.

## What a cut would save

Each of the 911 dependencies was dropped in turn from the week's builds, builders' and promotion's, on 6 places. 717 change nothing, since the crate is needed by way of
another. Of the other 194, eleven stand over the 0.45% at which `CRATE_SPLIT_BY_ITS_USERS` looks at a cut again. The first five:

| dependency dropped | minutes of 8,132, at most | what the upper crate uses of the lower |
|---|---|---|
| `lane_batch` on `lane_tier` | 73 (0.90%) | one function, `direct::completed`: S3789 |
| `lane_tier` on `land_hand_in` | 61 (0.75%) | the hand-in's own rules, in two files |
| `land_run` on `land_filing` | 60 (0.73%) | `file_staged::file_rows`, at three calls; it rests on much of that crate, and a crate above could hand it in: S3791 |
| `land_hand_in` on `land_run` | 59 (0.72%) | the landing itself: `Land`, `HandHold`, `phase` |
| `checks` on `process_checks` | 51 (0.63%) | four checks, asked by name: S3791 |

- Nearly all of it is waiting: under one minute of any row comes from crates no longer compiled. A row counts the builds that end sooner; net of the few the model ends later, the first is 72.
- The other six, 0.57% to 0.48%, are in `real.txt`. Of them only the names used were looked up: `karo_queue` names `karo_lane` in over 70 places, and the lane's crates drive one another. They are not filed: what would have to move was not worked out.
- Most lie on the same chain, so together they spare less than their sum: the three filed 162 minutes, not 184 (`together.txt`). Each counts the cut as free, though what was used has to stand somewhere.
- The saving is uneven: of the 73 minutes, 44 fell on 2026-12-26 and 2026-12-28, and the last three whole days spared 1, 4 and 7.

## What a change at the foot of the chains costs

| crate edited | all above it compiled whole, on 6 places | its longest chain | real builds after an edit of it alone, in the week | a middle one took |
|---|---|---|---|---|
| `karo_project` | 11.6 min | 4.6 min | 183 | 74 s |
| `karo_text` | 11.6 min | 4.6 min | 336 | 126 s |
| `karo_os` | 11.6 min | 4.6 min | 273 | 97 s |
| `karo_records` | 11.0 min | 4.5 min | 230 | 102 s |
| `karo_lane` | 9.7 min | 4.1 min | 120 | 74 s |

With no crate waiting for another, the first column would be 0.1 to 0.3 minutes less. So what such an edit costs is how much stands above the crate, not that it
stands in a row. That is what `users_not_lines` already goes by.

## Method

- **Two builds from nothing** of every test and program of the workspace at `f7d37ddc8c9`, in a copy outside the trees (`make scratch-build`,
  `CARGO="test --workspace --no-run --timings"`): 701 s and 889 s, 227 units each, at load 20 to 48.
- **Why two, and the lower**: in the first, the tests of `karo_gate_land` took 245 s, where 49 real builds of them have a middle of 3.5 s. Alone it made that chain the longest, at 456 s.
  Other work on the machine can only add to a unit.
- `graph.js` lays units on a number of places, by who names whom (`cargo metadata`). Run alone it does a small case worked by hand: 9, 14, 5 and 6 s. Given each build's own
  seconds and 8 places it says 661 s for the 701, and 837 for the 889, 94% of both.
- `clean.js` reads cargo's timing pages (`clean.txt`), `generic.js` the machine code (`generic.txt`).
- `builds.js` takes the green test builds of the builders' trees and of promotion from the event logs, and `real.js` lays each one's units, at the seconds they
  took, as the crates stand and as if none waited, then drops each of the 911 dependencies in turn (`real.txt`). A crate is
  spared only where nothing that began its build is under it any more.

To run again: `cargo metadata --offline --format-version 1 > m.json` in `rust/`; `node builds.js m.json <git common dir>/karo-events <from> > b.jsonl`;
`node clean.js m.json c.json <timing page>...`; `node real.js m.json b.jsonl c.json cuts`, which takes a few minutes; `node generic.js <target>/debug/deps`;
`node together.js m.json b.jsonl c.json '<upper>><lower>' ...` for several dependencies at once.

## Limits

- The minutes of real builds are laid out by the model, not timed; whether someone waited on each was not read. They ran for 10,465 minutes in all.
- Six places are the 8 less the 2 kept for promotion. Other builds share them, so a builder often has fewer: on 2, chains cost 10% and not 26%.
- How much of a library comes before its metadata was read in the builds from nothing (half, in the middle) and used for real builds too. If a crate above had to
  wait for the whole library, the gap would be 3,014 minutes (39%).
- The week's builds are laid by today's crates. 2,747 red builds are left out, and 1,474 that compiled no crate there is today.
- `generic.js` counts functions in the libraries, not in the tests, and by the crate a function is from. The standard library's generic code (62% of the bytes)
  is made for our types and would stay. The time the compiler spends on types before it makes code is not in it.
