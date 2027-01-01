# A launcher's start traced, and what it read for nothing (535 T32, 2027-01-01)

Every figure was taken on 22 cores at a load of 28 to 47; none is a calm machine's.

## Why 224 ms and 65 are not one figure

The same start of the old launcher cost 47 ms of processor at the middle in one run of `cpu.py` and 168 in another minutes before, and the program alone, whose
work never changes, 6 and 19 with it. So a start's milliseconds say what the machine was doing, and only two sides taken by turns, or the multiple
of the program's own, say what the launcher costs. At its quick spells the old start was already under the 65 ms that F535.T20 reckoned.

## Where a start went

`trace.sh 7 <launcher> --version` names the lines; the same start untraced, each part's least of 25, milliseconds passed (old, then new, in a quick spell):

| part | old | new |
|---|---|---|
| the shell begun | 3.8 | 3.4 |
| to the settings' rows | 2.4 | 2.1 |
| the library read | 6.1 | 3.2 |
| which build runs | 13.9 | 7.6 |
| the program itself | 3.5 | 3.5 |

What went, each work for nothing:

1. 75 KB of shell read and parsed at each start, `tool-refresh.sh` and `tool-command.sh`, where a start of a kept build asked four small functions of them.
2. All twelve tables of `names.toml` put together, for each of two or three trees' files, where a start asks three: 7.5 ms a file, then 1.0.
3. A `mkdir` of a folder that stood.
4. In the coordinator's and other trees on no builder's path, a `git` asked for the branch that one file says.
5. In a builder's tree handed the run's build, the manifests of every gate crate read by an `awk`, and nothing done with them.

Programs started by one start while develop is ahead of its build: 2 before, 1 after (`flock`, which 535 T09 put there in place of six).

## Old and new by turns

`cpu.py` of `../../2026-12-31/535-t09-order/`, 40 runs, a scratch copy of each tree read as promotion's tree is; the middle, and the least:

| start | old | new | a second round, old | new |
|---|---|---|---|---|
| the program of the gate alone | 15, 6 | - | 6, 5 | - |
| gate `--version` | 128, 43 | 103, 37 | 47, 35 | 41, 26 |
| gate `layout common` | 125, 43 | 111, 38 | 48, 38 | 42, 29 |
| guard `--version` | 131, 45 | 99, 35 | 49, 32 | 35, 27 |

Three rounds of 25 before them gave the gate 168 to 131, 49 to 40 and 54 to 41, the guard 167 to 126, 48 to 36 and 48 to 38. So the gate's start costs 13 to 24 in a hundred less and the guard's
21 to 29. A start handed a build in a builder's tree: 203 to 123, once, in two trees. The gain of whole suites is not timed.

`look.py` reads the coordinator's own launcher: 9.4 times its program before this change, and two libraries read and not asked.

## What is left

The shell's own reading of the launcher and of `tool-source.sh`, some 130 KB, most of it comments; the walk of two trees' settings; and the program.
A built program that chose the build in the shell's place would save at most the two middle rows, some 11 ms of a quick start, and a fix of it would reach sessions only by
a build, where one of the script reaches them by a file (FR-003). Not taken.
