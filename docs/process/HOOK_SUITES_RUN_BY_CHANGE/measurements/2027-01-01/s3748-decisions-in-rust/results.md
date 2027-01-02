# S3748: the builder-checks recipe's decisions asked of values in Rust (2027-01-01)

Which checks a change owes, and whose red does not count, moved from the recipe to `rust/gate/crates/rustc/src/rustc/start/asks.rs`; `tests/hooks/test-makefile-layout.sh` went from 184 checks to 140. 22 cores, load 27 to 50: no calm reading.

## What `make builder-checks` judged, load taken out

| the suite | parts it was given | seconds alone | bar |
|---|---|---|---|
| before S3748 | 2 | 9.7 | 1.7 |
| after the last cut | 2 | 4.7 | 1.7 |
| the same, given the parts the cores allow | 8 | 1.4, then 1.5 after the plan review's mend | 1.7, 1.47 and 2.55, as below |

Two causes, so two gains. The runner held a suite run by itself to 2 parts, while its expected time is divided by its 8: at the same code 16.2 and 14.6 s by the clock in 2 parts, 4.6 and 4.9 s in 8, some 3.3 times.
By that factor the old suite would have been judged at about 2.9 s in 8 parts (worked out, not run), and the work taken out makes the rest, about half.

The bar moved twice. With the cases taken out of the old lines' counts in `tests/hooks/expected-suites.tsv` the suite was expected to take 0.47 s, its bar 1.47 s: the first reading is within that and the second is not. The suite's lines were then estimated anew by the two agents of
`make expected-suites`, shown no time: 0.85 s, bar 2.55 s. Those lines stand. The judging is two readings, and the load correction is rough: an earlier, dearer cut read 2.8 s in 2 parts and a later, cheaper one 4.7 s.

## Processor seconds

| suite | processor s | load |
|---|---|---|
| old, on the old recipe | 119, 111 | 30 to 50 |
| old (on the new recipe, 31 checks red) and the first cut, by turns | 135, 135 and 54, 54 | 30 to 50 |
| now, 8 parts | 24.6 to 26.2 | 30 to 50 |
| now, 8 parts, by `look.sh`, three runs (7.2 to 8.3 s by the clock) | 43.1 to 43.7 | 41 to 43 |
| now, in one part | 28.5 | 42 |
| now, 8 parts, by `look.sh`, three runs beside other work | 22.8 to 45.8 | 50 to 91 |
| now, 2 parts | 25.9 | about 90 |

Where they go (`make suite-lines SUITE=makefile-layout`, 23.2 s in one part): 91 runs of make 15.8 s, 112 of git 2.0 s; the dearest case, `case_suites`, 2.9 s.

Programs started in one run, counted by a PATH of shims that each log a start and become the real program (one named by its whole path, and a subshell, is not seen): 3,123, of them 762 git, 570 bash, 400 cat, 299 rm, 218 mktemp, 130 cp, 114 grep, 101 make.
At the rates of `tests/hooks/expected-rates.tsv` (git 0.004 s, make 0.015, any other as a shell, 0.003) that is 11.3 processor s. The suite's expected 4.7 is for some 500 programs. The rest is not split; S3760.

## Faults planted in the recipe, one at a time: checks red of 140

None planted 0; a red let by 9; merge-rules never asked 4; tool-signals always asked 15; `lacks` ignored 3; every red spared 2; a usage exit skipped for any check 1; an old build asks nothing 1; the suites never run 2.
Four at once (orphans passed over, a settled stop that compiles, the two builds swapped, a changed runner unsaid): 4 red, the four named for them. A base dropped was not tried.

`look.sh` counts the names the recipe asks by that have no row in Rust: of 7, 0; with the row `lists` renamed, 1.
