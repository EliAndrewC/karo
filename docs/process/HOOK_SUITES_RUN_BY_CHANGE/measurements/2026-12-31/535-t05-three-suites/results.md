# parts.3, land-tooling and karo-guard, timed line by line and cut (535 T05, 2026-12-31)

All of it on 2026-12-31, on 22 cores that other work kept at a load of 48 to 91; no figure is a calm machine's. "Old" is each suite at 8eecd7fae97.

## Where the time went

`make suite-lines`, each suite in one part, traced:

| suite | seconds | load at its end | the most of it |
|---|---|---|---|
| parts.3 | 1239 | 78 | 1210 in 100 runs of `env ... make` in the fixture |
| land-tooling | 535, cut short | 89 | the landings, 5 to 20 each; `git` 44 in 322 calls |
| karo-guard | 522 | 81 | starts of the launcher; `pgrep` 47 in 116 calls; `sleep 0.05` 31 in 217 |

land-tooling's run ended at its case 4 on a syntax error: the file was edited while it was read, and its figures are of the cases before that.
karo-guard's two reds there were `suite-lines`' and the tree's own: under `bash -x` its check of a suite run by hand finds no suite, and in a builder's tree the
launcher says which kept guard runs, which its version check read as the answer (mended here).

One landing of the fixture at load 70: 16.0 s, of which nine starts of `scripts/gates/karo-gate.sh` were 1.0 to 1.9 s each. Such a start took 0.27 to 0.31 processor
seconds (three runs), the program it starts 0.02 s by the clock (one run). That cost is F535.T20.

One `make hooks-test` with every suite to run: 38.5 s traced, 13.5 of it the suites, 6.1 in steps under 0.06 s each, 2.1 the launcher asked for its binary.

## Processor seconds, user and system

| suite | old | new | checks old, new |
|---|---|---|---|
| land-tooling | 184.8, 150.8 | 52.9 (one run) | 67, 61 |
| karo-guard | 94.8 | 76.4 (one run) | 242, 242 |
| parts.3 | not timed | 238.1 (one run, load 88) | -, 104 |

Between the two land-tooling figures stands the suite with the stand-in and the copied fixture alone: 69.4 and 67.6, taken by turns with the old.
parts.3's old suite was not timed so: the ten minutes allowed for trials were up. What is counted there: 15 stub guards became 8, and 81 calls of `make` in the file 77.
One run each is too few for more than the size of the gain. All three are past the 20 s bar on this machine, and keep their lines in `tests/hooks/slow-suites.txt`.

## Faults put in on purpose

Seven in one copy of `scripts/land-tooling.sh`, each on a check that a case taken out had shared; every one went red, 9 checks of 61:

| fault | what went red |
|---|---|
| `.claude/workflows/` not tooling | a saved workflow is offered as tooling |
| a piece of the Makefile brings no page | a stale page refuses a piece of the Makefile too; a current page lands beside the piece |
| a failed lint stops nothing | ...and stops before the tests and the guard suites start |
| a landing not recorded as landed | ...and a landed run records landed |
| the ledger does not come unnamed | the ledger lands unnamed when the tree changed it; ...and says so |
| the checks see the caller's escapes | the checks saw no escape, the push saw it |
| the push's backup left on | the push saw SYNC_BACKUP=off, and a refusal's reason is shown |

None was put into the Rust of `messages check`: the two cases of `parts.3` moved there are held by assertions that stood already, read and not tried.

`cases.tsv` is the map: `stays`, `out` with what holds it, or `move`, for F535.T06. `look.py <start>` prints the figures of this task's look.
