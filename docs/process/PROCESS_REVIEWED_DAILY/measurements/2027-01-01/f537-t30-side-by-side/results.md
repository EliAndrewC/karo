# How long a run of many crates takes, and a limit that grows as that does (537 T30, 2027-01-01)

**Decides**: that a run may take its step's estimate times its amount to the power `grows` of `.settings/step-times.json`: 0.6 for crates, 0.8 for hook suites. It was the amount itself.

**What large runs take**: runs of `promotion:rust-changed` of 2026-12-24 to 31 that ended well, their load taken out, in seconds. Quiet is a slowdown by the load of 1.3 or less; all that are judged, 2.24 or less.

| crates | quiet: runs, usual, slowest tenth, longest | judged: runs, usual, slowest tenth, longest | limit before | limit now |
|---|---|---|---|---|
| 3 to 5 | 104: 8, 33, 123 | 195: 11, 49, 161 | 120 for 4 | 91 |
| 7 to 14, about 10 | 42: 39, 86, 134 | 103: 45, 103, 357 | 300 for 10 | 158 |
| 21 to 42, about 30 | 17: 73, 128, 239 | 74: 75, 239, 593 | 900 for 30 | 305 |
| 43 to 88, about 60 | 1: 200 | 12: 122, 242, 256 | 1,800 for 60 | 462 |

The slowest tenth grew with the crates by the power 0.61 on the quiet machine (193 runs) and 0.60 over all judged (471); the usual run by 1.09 and 0.89, since a small change is often nearly all kept. The limit is for the slowest, so 0.6 is taken. Of the other
steps with runs enough, the slowest tenth of `make:builder-checks` grew by 0.26 and that of `builder-checks:build` by 0.02; that of `builder-checks:reach-pick` by 0.97, nearly as the crates do.

**Hook suites**: 151 judged runs of `check-tier` with suites; from four suites on the usual time grew by 0.82, and by 0.81 in the 56 runs at a slowdown of 1.5 or less. The slowest tenth rests on a few runs of 1,346 s and tells no power. Here the wait for a processor alone is taken out, not its speed.

**What the limits do**: the 14 days of logs to 2026-12-31 read twice from nothing by this task's build on two scratch repositories, the first with both powers 1. Slow runs are those of 2026-12-25 to 31.

| | as it was | now |
|---|---|---|
| slow runs of `promotion:rust-changed`, of 648 judged; seconds | 0; 0 | 11; 958 |
| slow runs of `make:builder-checks`, of 2,360 judged; seconds | 100; 9,879 | 129; 16,708 |
| slow runs of `builder-checks:reach-pick`, of 1,526 judged | 19 | 28 |
| slow runs of all steps | 4,257 | 4,368 |
| flags above, below, slower, tail | 74, 6, 15, 128 | 74, 6, 15, 130: the tails of `promotion:rust-changed` and `check-tier:build` are new |
| `FLIPPED` of `make step-times TEXT=1` | 6 | 6 |
| slow runs named that were passed over before, by `look.py 2026-12-27 <the kept days>` | 0, of 99 | 14, of 106 |

With the crates' 0.6 for suites too, `promotion:hooks-changed` was flagged above its estimate; with their own power it is not.

**Three of the new ones, from their lines**: check-3973, 593 s for 25 crates, where the usual run of 21 to 42 took 75 s; check-4814, 373 s for 33; check-4812, 357 s for 13. The run this was filed for, check-5139, took 1,165 s by the clock for 60 crates: at the most load that is
judged, 2.24, that is 520 s, past the 462 s. It ended red, which a slow run may.

**What this cannot say**: there is one quiet run of over 42 crates, so the limit at 60 rests on the power and on the 12 judged. `builder-checks:reach-pick` is let take less than its crates one after another: of its nine new slow runs, 12 to 47 s for 35 to 70 crates, each is
over twice what its estimate reckons, 0.1 s a crate. `look.py` finds no crates for a stage of the lane, so it does not tell of `promotion:` steps.

**Took**: 326 to 357 s of processor time a reading of 14 days, a build in it, the same with both limits.

**Again**: in a scratch repository whose `.git/karo-events` is a link to the logs, with a copy of `karo-lane/lane.jsonl` and of `.settings/`: `KARO_GATE_OWN_BUILD=1 <tree>/scripts/gates/karo-gate.sh measure step-times TEXT=1`; then `compare.py` of `2026-12-31/f537-t18-real-work/`, and `look.py`.
For `fit.py` the function `row` of `day.rs` was made to write a line for each run, with both powers 1; `suites.py` reads the logs themselves.
