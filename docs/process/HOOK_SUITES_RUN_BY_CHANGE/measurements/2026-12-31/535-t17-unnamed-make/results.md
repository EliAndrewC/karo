# Which suites a Makefile edit picks, before and after a make on the tree is seen (535 T17, 2026-12-31)

Read on the tree of 2026-12-31 (develop `cb266d98d4`) by `look.sh`, beside this page, with `KARO_LOOK_GUARD=` naming develop's guard and then the changed one.
Again: `make look-script SCRIPT=docs/process/HOOK_SUITES_RUN_BY_CHANGE/measurements/2026-12-31/535-t17-unnamed-make/look.sh`.

| guard | suites that run the tree's make | of them not picked | picked in all |
|---|---|---|---|
| develop's | 2 | 1 (`test-builder-brief-hooks.sh`) | 42 |
| the changed one | 2 | 0 | 32 |

- **Newly held**: `builder-brief-hooks.sh`, and `no-poll-hooks.sh`, a doubt: it has the word `make` and hands the root on inside a payload.
- **No longer held, wrongly held since S3316**: 12 suites. S3316 gave `names_in_tests` (`tests/hooks/makefile.sh`) the form `root=$1; shift`, and
  `layout-world.sh` calls it with `${BASH_SOURCE[0]%/*}/../..`; the rule knew neither, so each suite that uses them counted as reading the Makefile. On a
  tree of before S3316 develop's guard picked 26.
- **Over the promotions** of 2026-12-30T22:00Z to 2026-12-31T18:40Z (`535-t01-what-woke/replay.py`, 49 runs): 39.6 suites a run, from 38.1, and no red
  suite left out by either guard. Most of those trees are of before S3316, so they show the two suites added and little of the twelve left out.
- **Not shown**: the time of the key's reading with an optimized guard. `runs_make` is asked only of the 23 guards whose key lacks the Makefile.
