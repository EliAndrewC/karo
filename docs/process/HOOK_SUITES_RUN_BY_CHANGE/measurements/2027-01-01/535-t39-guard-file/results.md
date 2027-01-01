# The guard-file-hooks suite spells its calls itself (535 T39, 2027-01-01)

The suite of 24 checks before and after, on 22 cores at a load of 35 to 50.

| | before | after |
|---|---|---|
| starts of `jq` | 27 | 0 |
| starts of `sleep` (0.05 s each) | 6 | 0 |
| starts of `basename` | 7 | 0 |
| real starts of the launcher | 5 | 2 |
| processor seconds, five runs of each by turns, middle one | 2.08 | 0.99 |
| least green time | 1.5 s (535 T13) | 0.9 s (`make hooks-test SUITE=guard-file-hooks`, four runs: 0.9, 2.8, 3.7, 4.2) |
| checks passed | 24 | 24 |

Starts are counted in the shell's own trace (`bash -x`). The suite should take 0.21 s and its bar is 1.21 s.

With the pauses out, 40 runs, eight at once, each with a temp directory of its own as the runner gives it: 40 green; the old suite the same.
Runs that share one temp directory fail each other, since the guard's mark of a call is named by the call's id: a fact of running it so by hand.
With the first ask of the guard taken out of `scripted`, 5 checks turn red. `js` writes what `jq` writes for six strings with quotes,
backslashes, tabs, a newline and `&`.

`look.py` counts what the looks ask.

`tests/hooks/test-gm-tree-hooks.sh` had the same pause round the same look (`karo_hooks::after_script`), three times a run. Without it: 40 runs,
eight at once at a load of 42, all 32 checks green in each.
