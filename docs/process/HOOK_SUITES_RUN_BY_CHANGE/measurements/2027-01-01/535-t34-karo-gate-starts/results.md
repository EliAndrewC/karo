# karo-gate.6 and .25: starts and builds taken out by asking the function that decides (535 T34, 2027-01-01)

Counted in `make suite-lines` runs, which trace each line; the machine stood at a load of 46 to 62 on 22 cores, so no seconds are compared: not timed, settled by count.

| suite | what | before | after | how counted |
|---|---|---|---|---|
| karo-gate.6 | starts through `lgate` | 152 | 78 (77 in an earlier run) | traced; before: 535 T22's run of the same code |
| karo-gate.6 | starts through `both` | 9 | 14 | the same; each now answers what two or three starts did |
| karo-gate.6 | places in the file that start the launcher | 190 | 117 | `look.py`, on both copies |
| karo-gate.6 | real refreshes | 11 | 12 | traced; this work changed none; why the two runs differ by one was not looked into |
| karo-gate.25 | real builds that asked one token decision | 2 | 0 | read from the suite |

`karo-gate.5` is as it was: its builds ask which SLOT is taken, and no one function names that (F535.T36).

## What holds the cases

`cases.tsv` names each moved case and the function it asks: `tools_which`, `tools_kept_any`, `tools_same`, `tools_command_same`, `_build_slot_first`, `_build_slot_grown`.
Some of the starts left may still be taken out: each was not shown to need the launcher.
Each section with a path of its own through the launcher still starts it, which shows that the launcher asks those functions.

## Faults planted

In a scratch copy of the libraries, thrown away after. Each turned a moved case red:

| fault | a moved case red in it |
|---|---|
| every word taken for one the kept build knows | `.6` a flag the tree adds: its own |
| a review's tree taken for a builder's | `.6` the review tree: develop's, none its own |
| the lane crate taken for every command's | `.6` a lane edit, a check: the kept build |
| an untracked file not seen in the compare | `.6` a new untracked file in a crate it builds on |
| a hook's call not develop's in every tree | `.6` by develop's own rule: a hook's in a builder's tree is develop's (new: no case saw this fault before, each hook's case standing in a role's tree) |
| a critical build refused its first token | `.25` one place lent: a critical build starts at once on the other |
| a critical build grown onto the second critical place | `.25` kept back: a critical build grows by neither |
