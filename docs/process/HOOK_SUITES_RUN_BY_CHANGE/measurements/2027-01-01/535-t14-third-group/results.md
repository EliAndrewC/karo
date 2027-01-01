# The third group's ten suites, timed line by line, their largest causes taken out (535 T14, 2027-01-01)

All of it on 2027-01-01, on 22 cores that other work kept at a load of 25 to 75; no figure is a calm machine's. "Old" is each suite at 075b712b5e5, "new" with this task's changes.

## Where the time went

`make suite-lines`, each suite once, in one part, traced, before any change:

| suite | seconds | load at its end | the most of it |
|---|---|---|---|
| karo-hook | 66.2 | 74 | spread: 113 launches of the hook; refreshes and moves of the running build |
| karo-gate.4 | 21.6 | 63 | the real launcher asked for `layout` 8 times, the dearest 6 of them 6.7; 25 launches |
| karo-gate.21 | 20.9 | 53 | 57 starts of the two launchers, 16.6; 61 sleeps of 0.03 s, 2.3 |
| karo-gate.23 | 18.7 | 43 | 13 refreshes and side builds, 17.5 |
| idle-tests-hooks | 15.0 | 37 | 159 sleeps of 0.1 s, 10.5 |
| review-round-hooks | 7.2 | 42 | 55 starts of the guard, 4.6; 12 of `state`, 1.0 |
| measure-hooks | 5.3 | 34 | 68 starts, 3.5; `jq` 0.5 |
| builder-brief-hooks | 2.8 | 36 | 54 starts, 1.9 |
| builder-confine-hooks | 2.8 | 33 | 72 starts, 1.6; 149 of `jq`, 0.5 |
| discard-hooks | 2.3 | 36 | 62 starts, 1.4 |

`review-round`, `measure`, `builder-brief`, `builder-confine` and `discard` ask the guard itself since 535 T24. No needless cause was found left in them but the starts that end as their cases move.

## Before and after

Each suite by itself, old and new by turns, all green but where said. Processor seconds are of user and system; what a detached build takes is not in them.

| suite | old, processor | new | old, waited | new | load |
|---|---|---|---|---|---|
| idle-tests-hooks | 4.6, 4.6, 5.3 | 4.4, 4.7 | 15.1, 15.3, 16.4 | 9.8, 10.7 | 25 to 46 |
| karo-gate.21, one turn | 17.4 | 12.2 | 41.0 | 25.2 | 51 to 55 |
| karo-gate.23, one turn | 18.4 | 13.1 | 27.8 | 17.2 | 48 to 52 |
| discard-hooks, one turn | 2.28 | 2.16 | 2.0 | 2.0 | 52 |
| karo-gate.4 | 11.2, 10.0 | 10.2, 10.5 | 12.5, 11.9 | 11.8, 12.4 | 25 to 33 |
| karo-hook, one new run | 26.4, 22.0 | 24.7 | 52.3, 26.0 | 41.8 | 40 to 57 |

- `karo-gate.4` and `karo-hook` show no gain: theirs is less than one run differs from the next, though `karo-hook` starts 30 launches fewer and `karo-gate.4` asks the launcher for a layout once in place of each time.
- `karo-gate.21` and `karo-gate.23` rest on one turn each, and the starts taken out agree with them: 17 cases of the guard's launcher, four refreshes.
- Further turns are `not timed`: this task's trials had taken 13 minutes, past the 10 that a task has. The look of `ident.json` reads the suites after the landing.
- `review-round`, `measure`, `builder-brief` and `builder-confine` are unchanged and were not timed by turns.

## What the time left is

By the counts of `expected-suites.tsv` and the rates of `expected-rates.tsv`, in processor seconds; "now" is the middle of the new runs above:

| suite | sum of its needs | now | times above |
|---|---|---|---|
| karo-hook | 1.99 | 24.7 | 12 |
| karo-gate.21 | 2.07 | 12.2 | 6 |
| idle-tests-hooks | 1.25 | 4.6 | 4 |
| karo-gate.4 | 0.87 | 10.4 | 12 |
| discard-hooks | 0.81 | 2.2 | 3 |
| karo-gate.23 | 0.36 | 13.1 | 36 |
| the six changed | 7.4 | 67 | 9 |
| review-round, measure, builder-brief, builder-confine | 1.30, 0.32, 0.29, 0.12 | not timed | |

- The five guard suites and `review-round`: a start of the guard, a shell and a `jq` or two for each case, which the cases marked `move` end (F535.T15).
- `karo-gate.4`, `karo-gate.23`: real refreshes, each what a case asks. `karo-gate.21`: starts of a launcher, each a way that a source is put back.
- `karo-hook`: launches and refreshes spread over its sections with no single cause. How its 24.7 divides is `not accounted for`.

## A fault of this task's own, found and mended

With the stand-in run cut from 0.6 s to 0.05 s, `idle-tests-hooks` went red in case 4b ("second record (the skip)"), 2 of 62 runs. A record is named by its second, so a skip in the same second wrote over the run's own record.
The case now waits that second out: 40 copies side by side and 14 in turn were green after it, at a load of 40 to 50.

## Faults put in on purpose

Each was put back after it.

| fault | what went red |
|---|---|
| `tools_drive` does not read the setting `all` | `karo-gate.23`: "all, set since: on the laptop", "a link somebody else made stays" |
| `tools_target` takes another's link away | `karo-gate.23`: "a link somebody else made stays" |
| `karo-guard.sh` does not ask `sources_moved` | `karo-gate.21`: the guard's four checks of a file and a directory put back |
| `karo-hook` does not see its guard's crash | `karo-hook`: section 4b |
| `tool-source.sh` names no switch home | `karo-gate.4`: from section 1 on |
| a discard behind git's own options, of a second file, or only mentioned, is misread | `an_option_of_git_before_the_subcommand_hides_nothing`, `every_spelling_that_discards_a_modified_file_is_refused`, `a_command_only_mentioned_passes`, `removing_a_worktree_that_holds_uncommitted_work_is_refused` |

No fault was put in for the later breaks of `karo-hook`'s section 3, asked of two events now, nor for case 7 of `idle-tests-hooks`.

`cases.tsv` is the map: `stays`, `out` with what holds it, or `move`, for F535.T15, with the Rust rows that are still lacking. Every Rust test it names is in its file; what a row still lacks was found by reading the tests against the suite's cases.
`look.py <start>` prints the figures of this task's look; since 2026-12-31T00:00Z it read 293 s over 962 green runs.
