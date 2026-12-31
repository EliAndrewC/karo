# What woke each guard suite in the night's promotions (535 T01, 2026-12-31)

Read by `replay.py`, beside this page: promotion's pick asked again of each promotion from 2026-12-30T22:00Z to 2026-12-31T14:40Z that ran a suite,
on the tree it judged, for all its changed files and for each alone. 41 runs, repairs' runs among them; the spec's 20 are of the same night. A suite
split into shards counts once here (70 names), where the spec's 57 of 93 counts each shard.
Again: `make look-script SCRIPT=docs/process/HOOK_SUITES_RUN_BY_CHANGE/measurements/2026-12-31/535-t01-what-woke/replay.py ARGS="2026-12-30T22:00:00Z 2026-12-31T14:40:00Z"`.
The table, a row for each group of suites that the same files woke: `before.tsv`.

- **Which route**: all 1,573 picks came by a guard's own sources (`deps --own`), 38.4 suites a run. None came by S2882's second run, which landed after that
  night.
- **The causes**, by the picks each touched, and those nothing else would have made (a pick often has several):

| cause | picks touched | by it alone |
|---|---|---|
| the Makefile and its pieces (`scripts/make/`) | 795 | 183 |
| a shared module of the guards' Rust | 786 | 491 |
| the shell libraries (`scripts/hooks/lib/`) | 607 | 44 |
| `setup-dev-env.sh` | 324 | 32 |
| a script of `scripts/gates/` | 264 | 0 |
| a suite's own file | 98 | 3 |
| a guard's own Rust | 97 | 19 |
| a `CLAUDE.md` under `scripts/` | 83 | 10 |
| the harness | 70 | 6 |

- **The files that wake the most** (suites, over all the runs, and runs): `tool-refresh.sh` 471 in 14, `setup-dev-env.sh` 324 in 9, `tool-source.sh` 306 in 9,
  `tool-command.sh` 244 in 7, `gate.mk` 214 in 6, `tool-running.sh` 194 in 6, `hooks-test.mk` 192 in 6, `engines.sh` 186 in 5, `held_git/src/state.rs` 184 in 4,
  `os/src/tool.rs` 174 in 6.
- **Why a suite reads them**: mostly it does not. The word `Makefile` in a suite's code, or in a shell library it runs under, held it to the Makefile, so to every
  piece, so to every script a recipe names: `tool-refresh.sh`, `setup-dev-env.sh` and the rest. Most of those suites write a Makefile of
  their own into a fixture. A shared Rust module is read by the guards it wakes, by 467 T38's rule of direct readers.

## After the change

The same 41 runs, picked by the changed guard (`own/tree_root.rs`):

- **36.0 suites a run, from 38.4.** In the latest 20 of them 41.9, from 44.2. The spec's 20 or fewer is not reached.
- On the tree of 2026-12-31 one edited piece of the Makefile, with nothing else, wakes 26 suites, from 38.
- **No true red is missed**: the 26 suites red in 12 of the runs are all still picked, S3317's repairs (r785 to r801) among them. Two earlier forms of the rule
  missed three of them, `check-tool-signals` (check-5083), `guard-log` (check-5107) and `project-tools` (check-5108); the forms that count as doubt come from these.
  A third form picked 35.4 a run and missed none, but did not know the root taken as `${here%/tests/hooks}`, as `guard-cases.sh` has it; knowing it adds 21 picks.
- Four runs pick one or two suites more: a file that a suite names by `$ROOT/<path>` now chooses it.

## What it does not show

- **The larger part stands**: a shared Rust module alone makes 491 of the 1,573 picks, and most runs that change a Makefile piece change such a module too, which is why
  the night's saving is small. The plan keeps the rule of direct readers (its D1), so this task left it. It is T02's to weigh.
- Whether a suite left out would have been red cannot be seen for a suite that was green. No suite was run for this page.
- The pick was asked by one guard of 2026-12-31 for all the runs, not by the guard each run had. It gives the same number as the run's own log in every green run.
- No time was taken: the load was 29 to 79 on 22 cores.
