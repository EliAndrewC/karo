# What `lane_batch` no longer waiting for `lane_tier` spares (S3789, 2027-01-02)

The library `karo_gate_lane_batch` used one function of `karo_gate_lane_tier`, `completed`. It now stands in `karo_gate_lane_base`, which both already build on.

**The saving shows on the moved tree: 82 of 8,216 minutes (1.00%), over the 0.45% of `CRATE_SPLIT_BY_ITS_USERS`.** 911 builds end sooner, the middle one of them by 4.1 s.

| builds since 2026-12-26 | minutes before | after | spared |
|---|---|---|---|
| all | 8,216 | 8,134 | 82.3 (1.00%) |
| builders' | 6,446 | 6,386 | 59.6 (0.92%) |
| promotion's | 1,771 | 1,748 | 22.7 (1.28%) |

- It is uneven: 49 of the 82 minutes fell on 2026-12-26 and 2026-12-28. Every day stands over 0.45%; the least is 2027-01-01, with 0.55%. All days: `moved.txt`.
- 102 builds end later in the model, by the order in which it hands out the places; the 82 minutes are net of them.

## Method

- The green builds of the event logs from 2026-12-26 to 2027-01-02T05:32Z, 10,655 of them, read by `builds.js` of `../../2027-01-01/standalone-s1642-chains/`.
- `moved.js` lays each build's units, at the seconds they took, on 6 places: once by `cargo metadata` of the tree before the move, once by that of the tree after it.
  What of a library's seconds comes before its metadata is S1642's reading of two builds from nothing.
- Before the move, that record's `together.js`, which drops the dependency and moves nothing, said the same 82 minutes.

To run again: that record's `builds.js` and `clean.js`, then
`node moved.js <its graph.js> <metadata before> <metadata after> <builds> <clean>`. `look.py <from>` prints the three figures of the look.

## Limits

- The minutes are laid out by a model, not timed, and whether someone waited on each build was not read.
- Six places are the most a builder has; with fewer, less is spared.
- The units' seconds are those before the move: the function's own 50 lines now compile in `lane_base`, which is not priced.
- Spared and not counted: after an edit of `lane_tier` alone, the library of `lane_batch` is not compiled again. Its tests still are, since they run `lane_snapshot`'s.
