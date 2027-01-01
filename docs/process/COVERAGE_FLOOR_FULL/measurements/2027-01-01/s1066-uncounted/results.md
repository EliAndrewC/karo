# S1066: the lines of code no coverage report holds

Method: `make look-script SCRIPT=docs/process/COVERAGE_FLOOR_FULL/measurements/2027-01-01/s1066-uncounted/uncounted.py ARGS=<commit>`, 2027-01-01: every binary's root and every `.rs` file under a crate's
`tests/`, in lines of code (blank lines and `//` lines left out).

| commit | uncounted lines | binaries | past 40 lines | files under `tests/` |
|---|---|---|---|---|
| `d96f2db62bb^`, before the map project left | 417 | 24 | 1, `hamlet.rs` | 0 |
| `27becc764e`, before this change | 102 | 10 | 0 | 0 |

The refusal itself, run once over the 89 crates of the second commit: 33 ms, none refused. Past cases: `hamlet.rs`, and the test of F538
trial 2, which its builder took back before any commit; 2 caught of 2, and none of the other 23 binaries stopped.
