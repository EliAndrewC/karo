# parts.3, land-tooling and karo-guard, timed again and cut (535 T23, 2027-01-01)

All on 22 cores under other work, load 25 to 55; no figure is a calm machine's, and no two sides were taken by turns: the ten minutes allowed for
trials were up. Bars by `make expected-suites` (3 times 4.1, 4.0 and 9.4 s): 12.3, 12.0 and 28.2 s.

## Where the time went, before (`make suite-lines`, one run each, one part, traced)

| suite | seconds | processor s | load at its end | the most of it |
|---|---|---|---|---|
| parts.3 | 141.8 | 129 | 31 | 133 in 75 runs of `make` |
| land-tooling | 52.5 | 41 | 36 | its landings, 1.6 to 4.8 s each |
| karo-guard | 141.6 | 45 | 55 | starts of the launcher, and waits for the builds they leave running |

`karo-guard` had one red there, the one 535 T05 names: under `bash -x` its check of a suite run by hand finds no suite.

One run of `make hooks-test` with every suite unchanged: the gate's launcher to note the goal (0.15 to 0.56 s), `nproc` seven times, and `basename`, `awk`,
`tee` and `mkdir` for each name on the roster.

## After (untraced, so not to be set beside the table above as a gain)

| suite | seconds | processor s | load at its end | checks |
|---|---|---|---|---|
| parts.3, the recipe and the copied Makefile | 114.9 | 118.5 | 35 | 104 |
| parts.3, as handed in but for one line of set-up | 89.7 | 102.1 | 25 | 104 |
| land-tooling, its script alone changed | 36.5, 22.6 | 33.5, 22.3 | 53, 33 | 61 |
| land-tooling, as handed in | 12.9 | 11.8 | 34 | 61 |

- `land-tooling` stands 0.9 s above its bar on a loaded machine. `parts.3` and `karo-guard` stay past theirs; `karo-guard` is not changed.
- Of `parts.3`'s 60 or so runs by `make` timed one by one (85.6 processor seconds), the dearest, 2 to 5 each, are those in which suites run: that is
  `tests/hooks/hookrun.sh`, F535.T26's.

## Faults put in on purpose

- Four in `scripts/land-tooling.sh` (the waiver of the owed rows, an ignore file as tooling, the checks' run without escapes, the gate's lock): 9 checks of 61 red, each of the four among them.
- `key_in` in `scripts/make/hooks-test.mk` saying yes to a stamp file that lacks the key: no check red at first. `parts.3` now lays a tier stamp of another key, and 6 of 104 go red.

`look.py <start>` prints the figures of this task's look; from 2026-12-31T20:00Z, before the change, the middle green runs add up to 262 s.
