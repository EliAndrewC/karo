# What a push asks the gate, and how many launches that takes (535 T18, 2027-01-01)

`count.sh`: one push of a plain fixture (a note changed, the route free, the review gate passed by its escape), three times with the scripts of
f902d7e348d and three times with this task's, the launcher the same but for its naming the program. 22 cores, load 46 to 47. It reads the
fixture's log of its launcher's starts and bash's `time`. The whole run took under 2 minutes.

| | launches | processor s (user and system) | wall s |
|---|---|---|---|
| old | 15, 15, 15 | 5.6, 5.6, 5.9 | 7.5, 8.9, 10.2 |
| new | 3, 3, 3 | 1.7, 1.6, 1.6 | 2.6, 2.2, 1.9 |

The three left: the first ask, which finds and names the program; the guard log's line, written only where a gate refuses or is escaped, so a plain push
has two; and `push-checks`, kept a launch so that the launcher still warns where the kept build is older than the data it reads. The same
questions are asked as before, each by a start of the program.

**Should take.** 15 git calls at 5 ms, 13 answers at 0.03 s and one launch at 0.15 s: about 0.6 processor seconds; 2.7 times above (9.3 before). The rest: two
more launches, and the small programs (`mktemp`, `tail`, `awk`) the two gates start; those were not counted.

The suite whole was run once with the new scripts, 243 checks green. It was not timed against the old: the count decides it.
`look.py <start>` prints the figures of this task's look.
