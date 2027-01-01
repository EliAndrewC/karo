# parts.3 asks the recipe's functions in place of some thirty runs of make (535 T35, 2027-01-01)

On 22 cores under other work, load 28 to 52; no figure is a calm machine's. Should take 3.3 processor s by `make expected-suites`.

## Old and new by turns (each suite whole, run alone; the recipe the same for both)

| run | seconds | processor s | load at its end | checks |
|---|---|---|---|---|
| old | 95.2 | 102.3 | 28 | 104 |
| new | 55.0 | 61.2 | 36 | 114 |
| old | 144.7 | 89.7 | 52 | 104 |
| new | 49.0 | 52.7 | 37 | 114 |

The mean goes from 96 to 57 processor s, 41 in a hundred less. Two turns are few, but the dearer new run is 28 s under the cheaper old one. The old
suite ran on the new recipe, so a change in what one run of the recipe costs is not in the table, and was not timed.

## Where the time went (a wrapper timing each call, one run each)

- Before: 72 runs of make, 108 processor s in them at a load of 40 to 45. The dearest: the first run 10.2, thirteen on older tools 17, five of the tier 11.7,
  four of the attempts 7.7.
- After: 41 runs of make, 39 processor s at a load of 33, and 28 asks of the functions, 3.2. The runs in which a suite runs are the most of what is
  left: `tests/hooks/hookrun.sh`, F535.T26's.

## Faults put in on purpose, one at a time, in `tests/hooks/hooks-pick.sh`

| fault | checks red of 114 |
|---|---|
| a tier run stands on any green | 4 |
| a suite named stands on its stamp | 1 |
| a suite not picked runs | 4 |
| an attempt's stamp is for every reader | 1 |
| a file changed meanwhile is stamped (the stamp's own key still refuses it) | 1 |
| the tools' commit is not read | 8 |
| a suite changed with its guard is not put off | 3 |
| a suite is held with no rendering | 1 |
| no suite is kept across a fix-up | 3 |

`cases.tsv`: each group that lost a run, what is asked now, and the real run that stays. `look.py <start>` prints the figures of this task's look; from
2026-12-31T20:00Z, before the change, the middle green run was 187 s.
