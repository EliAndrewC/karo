# The five dearest suites of the first group and three of the second, accounted for again (535 T25, 2027-01-01)

At 8139adb7c81, after F535.T18, T20 and T32. 22 cores at a load of 29 to 69, so waited seconds are the load's as much as the suite's.

## Where the time went, before any change

`make suite-lines`, each suite once, traced, in one part, two suites at a time; waited seconds.

| suite | seconds | the most of it |
|---|---|---|
| karo-gate.13 | 188 | starts of the launchers and refreshes, 129 |
| project-tools | 171 | 1,199 sleeps and 1,146 of `flock` while a detached build ends, 115; 29 starts of the launcher, 28 |
| project-suites | 133 | 11 runs of the suite runner, 130; eight launcher starts in a whole run, read from the code |
| review-gate | 88 | 73 runs of the gate, 67; the fixtures' git, some 10 |
| karo-gate.8 | 70 | 59 starts of the launcher, 59 |
| karo-gate.17 | 50 | waits for 16 fake suites, each starting a launcher, 27; 28 launchers by itself, 16 |
| karo-gate.16 | 45 | 268 looks at real refreshes, 19, and the waits for them |
| karo-gate.18 | 29 | how many builds start at once (section 1b), 13 of 20 processor seconds |

Of `karo-gate.18`, the looks of waiting builds: looking less often (0.02 and 0.05 s to 0.05, and to 0.1) moved the sum from 20.4 to 17.8 and 20.3, so they are little of it. In 1b the walk of `/proc`
for abandoned holders, made at each notice, was some 5 of the 13; the brokers of the builds that are up showed no gain when left out (7.8 to 7.6), so they stay in.

## Old and new by turns

Processor seconds, user and system, each suite as it runs by itself, all runs green. What a detached build takes is not in them.

| suite | old | new | load, old | load, new |
|---|---|---|---|---|
| karo-gate.13 | 71.6, 78.2 | 66.6, 70.0 | 34, 38 | 42, 55 |
| karo-gate.8 | 28.6, 29.6 | 22.8, 23.3 | 43, 36 | 39, 55 |
| project-suites | 30.0, 22.0 | 14.1 | 44, 34 | 36 |
| project-tools | 34.2, 39.1 | 33.0 | 33, 49 | 29 |
| karo-gate.18 | 22.6, 22.6 | 12.7 | 34, 54 | 33 |

The second new run of the last three was not taken: a task's ten minutes of trials were spent. So `project-tools` shows no gain beyond what one run differs from the next, and the other figures are of one or two runs a side.
Waited seconds are not compared. `karo-gate.13`'s key check alone took 15.4 processor seconds old and 7.0 new, and 16.5 and 3.8 with a fault planted.

The review gate, `karo-gate.16` and `karo-gate.17` were timed and not changed: what they start is what their cases ask about, and the gate's asks are F535.T18's.

## Faults put in on purpose

| fault | what went red |
|---|---|
| no file from outside a crate is keyed (`tools_outside` empty) | the key check, old and new form alike: the same 24 lines |
| a newer lockfile owes no build | `karo-gate.8`: Cargo.lock edited: built |
| a listed source that moved owes no build | `karo-gate.8`: six cases, `gate/src/main.rs edited: built` first |
| an ordinary build may start on every place | `karo-gate.18`: at ten: six ordinary builds start, and ten critical ones |

`look.py <start>` prints the figures of this task's look; since 05:00Z of the day it read 290 s before the change.
