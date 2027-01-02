# 534 T27: why a family's joined lint fix ended 101 after another family's, 2027-01-02

**Answer**: cargo's fix builds the crates it is asked for anew, all but those it first met as another's dependency, which it takes as fresh. A library built by a fix is
not the one a plain build made, so the kept libraries no longer fit the ones built anew below them. A word after `--` that no earlier call had makes the old libraries
stale, and the pass holds.

## How

`pass.sh` beside this runs one joined pass by hand with the fixer's own words, over the crates of the practice run (534 T25), on its commit ea3c8a3ea09 in a private clone with a
build folder of its own. The gate's crates first, then the guard's, in one folder, as the practice run had them. Load 28 to 52 on 22 processors, other builders at work.
The gate's order was both passes the first time and the second pass alone after that. For the last rows the folder was copied as the gate's pass left it, and put back before each.

## Runs of the guard's first pass

| folder before it | words | exit | what cargo said |
|---|---|---|---|
| the gate's two passes | the fixer's | red, in 20 s | `E0463: can't find crate for karo_hooks`, `karo_lane_facts`, in `karo_event_log` |
| a guard pass that held | the fixer's | 0 | |
| the gate's second pass | the fixer's | 101 | `E0460: found possibly newer version of crate karo_event_log which karo_set_down depends on` |
| the gate's second pass, with `-v` | the fixer's | 101 | the same; `karo_base`, `karo_check_rounds` and `karo_event_log` built as `forced`, the libraries between them not built |
| the gate's second pass | one lint held back named twice | 0, in 9 min 32 s | |
| the gate's second pass | with `--cfg=karo_fix_<time>`, as the fixer now gives it | 0, in 5 min 5 s | |
| the row above | the same words, the second pass (`--all-features`) | 0, in 2 min 44 s | |

The first row's exit was not kept: the script printed 0, which was `date`'s. Cargo's last line, `could not compile`, shows the red. All 24 crates were built in each pass
that held, so a fix call pays for every library of its family once: the 1.5 minutes that `../expected-times.md` gives the fixer are not shown, and may not be met.

With `-v` and a word changed, cargo gives `the environment variable CLIPPY_ARGS changed` for the lowest libraries and `the dependency ... was rebuilt` for those above.

## What fits it

- The practice run's two failures: the same order of calls, exit 101, 21 and 39 seconds. Their words are lost, so that it was this error is a GUESS.
- Over the last 5 crates alone the joined fix held there.
- The earlier tries by hand that held had a folder whose guard libraries a guard pass had made, or only one gate crate fixed before.

## Not measured

- The fixer's whole time with the work of T27: the third practice run (T34).
- The fixer itself over a batch: the passes here were run by hand with its words.
