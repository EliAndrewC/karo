# The second group's nine suites, timed line by line, their largest causes taken out (535 T12, 2027-01-01)

All of it on 2027-01-01, on 22 cores that other work kept at a load of 18 to 67; no figure is a calm machine's. "Old" is each suite at 78d33de3770. The
tenth suite, `readme-hooks`, went with its guard (S3446, fcca3278876) before this task; its lines in `tests/hooks/` are taken out here.

## Where the time went

`make suite-lines`, each suite once, in one part, traced, before any change:

| suite | seconds | load at its end | the most of it |
|---|---|---|---|
| no-poll-hooks | 74.5 | 45 | 129 starts of the guard's launcher, 44; `jq` 16 |
| main-tree-hooks | 65.3 | 67 | 68 starts, 39; the corpus, 173 more starts, eight at a time, 19 |
| karo-gate.16 | 44.5 | 47 | waits for real refreshes: 263 sleeps of 0.05 s, 18 |
| parts.2 | 35.5 | 24 | the runner started about 100 times; seven of its runs only wait out a bound or a sleep, one after another, 22 |
| coordinator-hooks | 30.5 | 20 | 99 starts, 23; 25 of the whole chain of guards, 4 |
| karo-gate.18 | 26.6 | 20 | at each of 5 counts, one build more than can start is waited on for 3 s |
| karo-gate.17 | 25.2 | 42 | 16 fake suites, polled each 0.1 s, 15; 25 launchers, 7 |
| guard-log | 23.2 | 22 | 78 starts, 19 |
| guard-file-hooks | 22.2 | 18 | 99 starts, 15; `jq` 6 |

## Before and after

Each suite as it runs by itself, in its own parts, old and new by turns, two runs of each, load 31 to 49, all green. Processor seconds are of user and system; what a detached build takes is not in them.
Waited seconds are the load's as much as the suite's.

| suite | old, processor | new | old, waited | new |
|---|---|---|---|---|
| main-tree-hooks | 30.0, 29.5 | 2.2, 2.4 | 14.5, 13.2 | 2.0, 2.0 |
| coordinator-hooks | 11.4, 13.0 | 4.1, 5.3 | 12.1, 14.8 | 4.2, 6.1 |
| guard-log | 16.1, 14.2 | 5.9, 5.6 | 21.8, 15.2 | 6.1, 5.6 |
| guard-file-hooks | 10.1, 10.1 | 3.7, 3.4 | 9.6, 9.8 | 3.8, 3.4 |
| no-poll-hooks | 19.8, 22.1 | 9.7, 10.3 | 10.3, 7.7 | 4.5, 4.2 |
| karo-gate.18 | 15.6, 13.3 | 11.7, 7.9 | 27.4, 27.7 | 14.6, 15.9 |
| parts.2 | 23.7, 23.4 | 23.6, 24.5 | 45.5, 48.3 | 27.6, 32.6 |
| karo-gate.17 | 9.3, 6.4 | 6.9, 8.7 | 32.4, 12.8 | 16.6, 18.1 |
| the eight, middle of two | 134 | 68 | 161 | 84 |

`karo-gate.17` shows no gain: its poll is gone, which is half of 0.1 s at each of 16 runs, less than one run differs from the next. `parts.2` does the same work and waits some 17 s less.
`karo-gate.16` is as it was: a trace of every bash it starts (33 s, 114,000 lines) finds its time in some twenty real refreshes, each the question of a case, in the second at a time that a query asks the lock, and in
four `sleep 0.5` that each show nothing happens.

Two things to know of the method. The old side has to be named `test-*.sh`: the launcher tells a suite by that name, and under another it took 76 processor seconds for `main-tree-hooks`, 16 cases red. And
`no-poll-hooks` was red once, in three cases of `writer-alive.sh`, in the one run that came while the guard was being built after an edit of its code; it was green in every run after.
Under `make suite-lines` it had one red more: the trace's file was inherited by the `bash -x` of one case, which now leaves it. The nine reds of `main-tree-hooks` there are of the trace too: `bash -x <suite>` is not seen as a suite.

## What the time left is

What each should take, by the counts of `expected-suites.tsv` and the rates of `expected-rates.tsv`, in processor seconds, a sum over every case:

| suite | needs | sum | now | times above |
|---|---|---|---|---|
| main-tree-hooks | 139 decisions, 1 launcher, 1 copy, 2 git | 0.24 | 2.3 | 10 |
| coordinator-hooks | 152 decisions, 2 launchers, 3 copies, 4 git | 0.38 | 4.7 | 12 |
| guard-log | 84 decisions, 1 launcher, 1 copy, 16 git | 0.32 | 5.8 | 18 |
| guard-file-hooks | 123 decisions, 1 launcher, 9 copies, 8 git | 0.52 | 3.6 | 7 |
| no-poll-hooks | 154 decisions, 1 launcher, 20 shells | 0.40 | 10.0 | 25 |
| karo-gate.18 | 57 decisions, 1 launcher, 5 programs, 2 shells | 0.28 | 9.8 | 35 |
| parts.2 | 64 decisions, 72 shells, 3 copies, 22 git, 5 makes | 1.33 | 24.1 | 18 |
| karo-gate.17 | 50 decisions, 3 launchers, 4 copies, 49 git, 1 shell | 0.82 | 7.8 | 10 |
| karo-gate.16 | 64 decisions, 1 launcher, 10 copies, 32 git, 2 programs | 0.79 | 15.2 | 19 |
| the nine | | 5.1 | 83 | 16 |

- The five guard suites, 26 of the 83: a start of the guard, a shell and a `jq` or two for each case, which the cases marked `move` end (F535.T13); in `no-poll-hooks` also ten calls of `writer-alive.sh`, each a walk of /proc and a start of the launcher.
- `parts.2`: some hundred starts of `hookrun.sh`, 0.39 processor seconds each, spread over its 380 lines with no single cause.
- `karo-gate.16`, `.17` and `.18`: the launchers and the build slots in bash, which are what they test; a start of a launcher is F535.T20's. How much of `.18` is the looks of builds that wait is `not accounted for`.

## Faults put in on purpose

| fault | what went red |
|---|---|
| a part of a condition that watches no file is let by | `the_permitted_wait_watches_a_file_and_nothing_else` |
| a subagent's Bash call is judged as the main session's | `a_subagent_a_session_with_no_clone_and_a_clone_with_no_pool_pass` |
| a write in the mirror is found and not moved | `every_command_the_old_guard_refused_is_allowed_or_moved` |
| no recipe comment is found to run | `the_recipe_detector_fires_on_each_hazard_and_passes_each_safe_form` |

`cases.tsv` is the map: `stays`, `out` with what holds it, or `move`, for F535.T13, with the Rust rows that are still lacking. `look.py <start>` prints the figures of this task's look; since noon of 2026-12-31 it read 471 s.
