# karo-gate.5 and .6: fake builds and starts taken out, and what each start left in .6 shows (535 T36, 2027-01-01)

Counted in two `make suite-lines` runs, which trace each line: the old suites at a load of 30 to 37 on 22 cores, the new at 23 to 25. The two are not compared by time: the load
differed, and no runs were taken by turns.

| suite | what | before | after | how counted |
|---|---|---|---|---|
| karo-gate.5 | whole fake builds (`slotted`) | 47 | 13 | traced |
| karo-gate.5 | starts of `karo-gate.sh` | 14 | 12 | traced |
| karo-gate.5 | programs `flock` started by the suite's own shell | 846 | 538 | traced |
| karo-gate.5 | asks of one decision (`slot_of`, `token_of`) | 7 | 40 | traced; each in the suite's own shell |
| karo-gate.6 | starts of `karo-gate.sh`, twelve of them refreshes | 118 | 100 | traced |
| both | places in the files that run a fake build or start the launcher | 183 | 137 | `look.py`, on both copies |

F535.T36's title said 97 starts of `.6` against 6 expected: `lgate` and `both` alone, 99 in the run before this work and 86 after.
One traced run each: `.5` 52.8 s, then 47.8 s; `.6` 115.5 s, then 60.1 s. What share of that is the lower load was not measured.

## The one function for a slot

`slot_of` (`tests/hooks/karo-gate-fakes.sh`) is the library's own `build_slot_take`, with the launcher's words and a ceiling of 0, its token step and its pause replaced: it answers
with the file taken, `none`, or `waits`. So no line of the launchers changed.

## The starts left in .6

`starts.tsv` names all 78 cases or steps and what only a start shows in each, as judged by reading them; no one else has checked that list.

| what only a start shows | places |
|---|---|
| a real build: made, named, put in place, or booked | 19 |
| the line it says, or what it hands the program | 15 |
| a setting only the launcher reads | 12 |
| the answer an earlier start kept, obeyed or asked anew | 10 |
| what one start asks of git | 8 |
| that the launcher asks the deciding function on this path | 7 |
| a wait, a refusal or an exit code | 5 |
| the layout command | 2 |

The 6 starts that `expected-suites.tsv` expects were an estimate from the cases' descriptions, and this list does not bear it out.

## Faults planted

One at a time in a scratch copy of the libraries, thrown away after:

| fault | a moved case red in it |
|---|---|
| the lane one place wide | `.5` knob small, one lane place held |
| places past the lowered count open | `.5` limit 8 (two cases), the sampler's limit 8 |
| a look at `ahead` read as a waiter | `.5` another tree's build beside a look at ahead |
| a free slot's old signer taken for a holder | `.5` ceiling, a free slot's old signer |
| the critical slot open to every build | `.5` 46 cases, among them not marked: critical-0 never taken |
| the lane's own tokens open to all | `.5` express (three cases) |
| no count cut to the tokens there are | the suite hangs earlier, at section 14b's one token, and was stopped at 170 s; asked alone, `.5` a reserve past the count answers `none` for `token-3` |
| every edit called none of the command's own code | `.6` 19 cases, among them KARO_GATE_OWN_BUILD=1: the tree's own, and the setting over an edit of its own crate |
| a comment alone counted as a change | `.6` a tree that edited comments alone; and the tree runs the kept build |

A reserve alone not cut to the count turns nothing red, as before this work: the next line of the library makes up for it, and the token is the same.

`cases.tsv` names each moved case and what it asks now. Five labels went, each a second reading of a build no longer made or of an answer another case holds; six were reworded to what the decision answers.
