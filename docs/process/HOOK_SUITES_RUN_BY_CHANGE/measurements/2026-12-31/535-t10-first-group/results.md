# The first group's ten suites, timed line by line, their largest causes taken out (535 T10, 2026-12-31)

All of it on 2026-12-31, on 22 cores that other work kept at a load of 48 to 135; no figure is a calm machine's. "Old" is each suite at be3aad61ad.

## Where the time went

`make suite-lines`, each suite in one part, traced, before any change:

| suite | seconds | load at its end | the most of it |
|---|---|---|---|
| karo-gate.13 | 156 | 74 | 52 starts of the launcher with the gate, 67 |
| project-tools | 151 | 76 | 1,192 sleeps of 0.05 s, 86; 28 of them in one wait that ran out |
| make-only-hooks | 136 | 80 | 149 starts of the guard's launcher, 68; `jq` 38; 1,649 of `awk` 19 |
| finished-run-hooks | 113 | 82 | starts of the launcher: `live` 22, `stop` 21, `stale` 18 |
| escalation-hooks | 91 | 63 | 62 starts at a Stop, 31; `jq` 14 |
| review-gate | 91 | 53 | 73 runs of the gate, 77, each starting the launcher for each thing it asks |
| karo-gate.20 | 89 | 58 | 12 refreshes of the tools, 25; waits for the builds beside them, 27 |
| context-cap-hooks | 56 | 49 | 118 starts of the launcher, 33; `jq` 21 |
| karo-gate.8 | 54 | 49 | 88 starts of the gate, 34, and 29 of `karo-rust`, 11 |
| project-suites | 48, cut short by its reds | 63 | 6 runs of the runner, 35 |

Ten calls of one guard by bash's `time`: through the launcher 2.9 processor seconds and 7.2 s waited, the guard itself 0.07 and 0.25.

## Before and after

Processor seconds, user and system, of each suite in one part, three at a time: one run of each side, the new first and the old after it, at a load of 55 to 70. What a detached build takes is not in them.
No sum of waited time is given: a second trace of `karo-gate.13` and `project-tools` took longer than the first, on the load alone.

| suite | old | new |
|---|---|---|
| context-cap-hooks | 16.2 | 5.8 |
| make-only-hooks | 31.0 | 13.7 |
| escalation-hooks | 20.7 | 9.9 |
| finished-run-hooks | 24.3 | 19.3 |
| review-gate | 47.8 | 27.5 |
| project-suites | 31.9 | 24.1 |
| project-tools | 24.9 | 18.6 |
| karo-gate.8 | 32.4 | 27.8 |
| karo-gate.13 | 61.9 | 52.9 |
| the nine | 291.1 | 199.6 |

karo-gate.20 is as it was: its refreshes and builds are what it tests. One run a side is too few for more than the size of a gain, and the smaller ones may be the load's.
All eighteen runs were green. No suite was held against its own bar, which is of waited time: every line in `tests/hooks/slow-suites.txt` stays. F535.T11
moves cases, and that brings down the four guard suites; of the five dearest the next part says what does.

Two reds came of the timing tool and not of the suites: it handed its own `SUITE=` to a suite that starts a make, and its trace's file and the form of its lines to `review-gate`, which reads a trace. Both are
mended, and both suites were green under `make suite-lines` on 2027-01-01. The ten reds of
finished-run-hooks and three of escalation-hooks in the first trace are of a builder's tree, where the launcher says which kept guard runs; called straight, the guard says nothing of it.

## What the time left is

Five suites hold 151 of the 200 seconds left, and `cases.tsv` marks two groups of their cases `move`: F535.T11 takes little of it. Measured 2027-01-01, load 36 to 46: each suite traced once in one part, each line
carrying the processor ticks of the suite and of what it had waited for. The trace's own cost is in the sums, so read the shares.

| suite | traced | starts of a launcher or of the script under test | other work | not accounted for |
|---|---|---|---|---|
| karo-gate.13 | 60.7 | 67 of the launchers, 29.9 | section 8a, a `realpath` and a `grep` or two for each file compiled in, 14.6; refreshes and builds waited for, 5.8 | 10.4, the trace of 58,000 lines in it |
| karo-gate.8 | 27.6 | 88 of the gate's launcher over a stand-in `cargo`, 25.2 | git, copies and waits, 2.0 | 0.4 |
| review-gate | 27.4 | 74 of `review-gate.sh`, 22.5: some 550 asks of the gate, `reviews owed` 282 of them | git and the fixture trees, 4.1 | 0.8 |
| project-suites | 31.4 | 11 of `project-suites.sh`, 30.8: within them some 65 starts of the two launchers, by `hookrun.sh` and the stamps | the message store, 0.3 | 0.3 |
| project-tools | 21.8 | 41 of the gate's launcher, 12.4 | 17 of `tool-running.sh` and `tool-source.sh`, 3.6; 380 polls of a build, 3.7 | 2.1 |

One start of the gate's launcher is 0.29 to 0.45 seconds here, where `expected-rates.tsv` has 0.05: F535.T20 makes it cheap. The review gate's asks are F535.T18's, to be made in one. F535.T25 takes the rest: section 8a,
the starts inside a project's run, the polls, and the five accounted for again once both are in.

What the nine should take, by the counts of `expected-suites.tsv` and the rates of `expected-rates.tsv`, in processor seconds. That is a sum over every case: `expected-suites.sh sums` divides by the parts a suite runs
side by side, which is waited time, and gives `review-gate` 1.74.

| suite | needs | sum | now | times above |
|---|---|---|---|---|
| context-cap-hooks | 135 decisions, 1 launcher, 3 copies, 1 make, 5 git | 0.38 | 5.8 | 15 |
| make-only-hooks | 152 decisions, 1 launcher, 1 copy, 15 makes, 5 git | 1.03 | 13.7 | 13 |
| escalation-hooks | 176 decisions, 1 launcher, 2 copies, 2 shells, 6 git | 0.37 | 9.9 | 27 |
| finished-run-hooks | 111 decisions, 1 launcher, 1 copy | 0.19 | 19.3 | 102 |
| review-gate | 90 decisions, 1 launcher, 85 copies, 396 git | 6.65 | 27.5 | 4 |
| project-suites | 5 decisions, 24 shells, 4 copies, 1 make | 0.42 | 24.1 | 57 |
| project-tools | 66 launchers, 36 shells, 5 copies, 47 git | 4.28 | 18.6 | 4 |
| karo-gate.8 | 49 decisions, 1 launcher, 4 copies, 41 git | 0.63 | 27.8 | 44 |
| karo-gate.13 | 101 decisions, 2 launchers, 3 programs, 6 copies, 1 make, 45 git | 0.97 | 52.9 | 55 |
| the nine | | 14.9 | 199.6 | 13 |

The four guard suites, 49 of the 200, are the cases marked `move`: each still starts the guard, a shell and a `jq` or two.

## Faults put in on purpose

| fault | what went red |
|---|---|
| `tool_store_prune` keeps a build however long unused | karo-gate.13: unused for 9 hours: gone, but for the newest two |
| the band begins two tokens past the cap | `a_builder_in_its_wrap_up_band_finishes_its_stop_point` |
| the guard refuses a pytest run | `a_pytest_command_or_mention_is_left_alone` |
| the band lets `make claims-owed` pass and not `make plan-verdict` | `every_other_kind_is_refused_naming_it`; `each_stop_point_step_is_let_through` |

`cases.tsv` is the map: `stays`, `out` with what holds it, or `move`, for F535.T11. `look.py <start>` prints the figures of this task's look; since noon of the day it read 1,166 s.
