# karo-gate.5, .6 and .25: what their time went on, and what was taken out (535 T22, 2027-01-01)

Measured on 2027-01-01, on 22 cores that other work kept at a load of 8 to 52. No figure is a calm machine's, and the task's 10 minutes of timed trials ran out before old and
new were run by turns. So the seconds below are single runs under unlike loads and settle no gain; the counts do not move with the load.

## Where the time went

`make suite-lines` on the old suites, each run alone in one part, load 10 to 13: `.5` 43.3 s, `.6` 69.5 s, `.25` 12.3 s. In `.6`, 181 starts of the launcher through `lgate` took 34 s of it,
36 refreshes of the shared tools 19 s, 18 starts through `both` 2.7 s and fixed waits 4.3 s. A start on a kept build is mostly git, which is the launcher's (F535.T32).

## What was taken out

| suite | what | before | after | how counted |
|---|---|---|---|---|
| karo-gate.6 | real refreshes | 36 | 11 | starts through `refresh` in the traced run |
| karo-gate.6 | starts through `lgate` | 181 | 152 | the traced run |
| karo-gate.6 | starts through `both` | 18 | 9 | the traced run |
| karo-gate.5 | whole builds to ask for the ninth token | 9 | 3 | read from the suite |
| karo-gate.25 | builds to ask one token decision | 13 | 0 | read from the suite |

`.5` also lost launches, refreshes and a second repository: one answer is read by every case it settles. Holders of a lock are one program each, and a wait starts none.

## Seconds seen

| suite | old | new |
|---|---|---|
| karo-gate.5 | 51.1 waited, 46.8 processor (load 8 to 14) | 38.6 waited, 34.3 processor (load 21 to 25), before the ninth token's cases were moved; 69.3 traced (load 36) |
| karo-gate.25 | 19.7 waited, 22.8 processor (load 19); 12.3 traced (load 10 to 13) | 13.4 traced (load 41) |
| karo-gate.6 | 124.4 and 97.1 waited, 123.6 and 96.4 processor (load 14 to 20); 69.5 traced (load 10 to 13) | 163.4 waited, 118.8 processor (load 34 to 37), before its second cut; 135.6 traced (load 33) |

`.6` reads slower in every new run, each at twice the load or more of the old: whether it got faster is not shown. `look.py` reads it from the green runs of the week after.

None is within its bar (`make expected-suites`: 15.5, 14.3 and 1.1 s). What is left goes on in two tasks: the number of starts and builds in F535.T34, what one start costs in F535.T32.

What each should take, by `tests/hooks/expected-suites.tsv` and `expected-rates.tsv`, in processor seconds:

| suite | git calls at 0.01 | copies at 0.03 | starts at 0.05 | programs at 0.03 | shells at 0.01 | waits at 0.1 | decisions at 0.001 | sum |
|---|---|---|---|---|---|---|---|---|
| karo-gate.5 | 148 | 18 | 1 | 16 | 48 | 19 | 231 | 5.15 |
| karo-gate.6 | 385 | 12 | 6 | 0 | 0 | 0 | 276 | 4.78 |
| karo-gate.25 | 0 | 1 | 0 | 0 | 0 | 0 | 100 | 0.13 |

## Faults planted

Nine, all at once in a scratch copy of the libraries, one or more for each group of moved cases, then thrown away with the copy. Each turned a moved case red:

| fault | red in |
|---|---|
| the critical path's tokens lent to all | `.25` kept back (two cases) |
| a waiting build's mark not heeded | `.25` short first, critical first, and the real build of "gate first" |
| a place lent past a critical build that is short of one | `.25` one place lent |
| the ninth token given at the word `eight` | `.5` ninth: policy eight |
| an untracked file not seen in the compare | `.6` rust/gate/new.rs, and a launch |
| the checks crate not `plan`'s, and not `push-checks`' | `.6` two rows of the edits that reach a command |
| every `claims --root` taken for paperwork | `.6` claims --root . other |
| a shared crate taken for a program's own | `.6` a crate both are built from |

All checks are green without them: 229, 257 and 47.

`cases.tsv` names each group moved and what holds it now.
