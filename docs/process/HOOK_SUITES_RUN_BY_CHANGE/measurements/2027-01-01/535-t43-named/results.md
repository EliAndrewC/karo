# The 90 processor seconds of five suites that no cause was named for (535 T43, 2027-01-01)

At 7c0d60caa5d, 22 cores at a load of 29 to 72. Each process of a suite, forks that start no program too, wrote its own processor nanoseconds at its fork, at each program it became
and at its end (a small library preloaded, `cpulog.c` beside this; the machine allows no `strace`). Writing them adds something to each process, so read the shares. One traced run a suite.

## Where it went

| suite | traced s | processes | starts of a launcher, the builds under them in | each start | the rest of it |
|---|---|---|---|---|---|
| karo-gate.13 | 77.6 | 7,595 | 69: 56.9 | 0.82 | the real tree's build lists, 6.5; ten looks twice, each taking the key anew, 4.5; the suite's own small programs and subshells, 9.7 |
| karo-gate.8 | 23.0 | 2,385 | 41: 18.5 | 0.45 | the tree put back before each case and the suite's own small programs, 4.5 |
| project-suites | 33.0 | 2,106 | within 11 runs, 10.5 apart from the suite runner | | the suite runner and the suites under it, 14.5; 170 starts of `ln`, one a file, and the forks round them, 2.3 and more; the rest of the script |
| karo-gate.18 | 14.6 | 3,043 | none | | 322 starts of `sleep`, most of them the library's looks; the rest is forks of waiting builds |
| project-tools | 40.5 | 3,739 | 31: 33.1 | 1.07 | the suite's own, 7.5 |

So no large thing stood hidden. The reckoning took 0.3 for a start, and a start with its build is 0.45 to 1.1: 141 starts at 0.3 are 42 s and took 108. That is some 66 of the 93, and F535.T42's.
The other part is the price of a process: 4 to 16 ms each at this load, a fork and the start of a program above all, in 18,900 of them. The same suite on the same files took 9.9 s at a load of 32
and 21.4 at 35 to 65, so a part of any such sum is the machine's.

One waste was found in the launchers themselves: for each build's key `tool_store_named` had `awk` read every line of each Rust file of the program, 2,285 files for the gate, to find the few that name a
module `*_tests`. 0.93 s of user time a key; with a `grep` that picks those files first 0.04. A build takes its key twice. The lists of ten programs of the real tree are the same, byte for byte, either way.

## Old and new by turns

Processor seconds, user and system, untraced, all runs green; two rounds, a slash between them.

| suite | old | new | load, old | load, new |
|---|---|---|---|---|
| karo-gate.13 | 78.0 / 76.5 | 71.2 / 57.3 | 72 / 47 | 35 / 43 |
| karo-gate.8 | 26.0 / 22.4 | 21.0 / 26.9 | 35 / 29 | 51 / 75 |
| project-suites | 32.0 / 31.4 | 20.4 / 23.0 | 32 / 46 | 47 / 66 |
| karo-gate.18 | 21.4 / 9.9 | 15.2 / 13.7 | 35 / 32 | 64 / 59 |

So `project-suites` shows its gain in both rounds, and `karo-gate.13` too; `karo-gate.8` and `karo-gate.18` show none past what the load does: the new second rounds ran at about twice the load of
the old. What is sure of them is the count: 322 starts of `sleep` less in `karo-gate.18`, 196 processes less in `karo-gate.8`, traced.

`project-tools` is not changed: F535.T44 has its repeated asks and a wait that turned it red under the trace.

`look.py <start>` prints the figures of this task's look; since 05:00Z of the day it read 212 s before the change.
