# What each guard suite should take, and how many are past their own bar (535 T21, 2026-12-31)

**Decides**: `tests/hooks/expected-suites.tsv`, the lines of `tests/hooks/slow-suites.txt`, and the groups of F535.T10 to T15.

| | suites |
|---|---|
| with an expected time | 94 of 94: 501 groups, some 6,300 cases |
| past their own bar (over 3 times what they should take, and 1 s more; both GUESSES) | 64 |
| past the flat 5 s, by the same least times | 47, as in the plan's method |
| past 5 s and within their own bar | 4: `clone-sync-hooks`, `karo-gate.1`, `makefile-layout`, `state-sync` |

So the flat bar named four suites wrongly and missed 21. The 21 are small, 1.3 to 5.0 s where their cases need under 1 s, and would save some 0.8 h a day together. `makefile-layout` lost its line of the slow list: its cases
start `make` some 160 times because that is what they test.

**The least times** are each suite's fastest green run in the event log since 2026-12-28 (`order.py`, 4.16 days), or its old line of the slow list where that is less. No suite was run for them. The machine was never calm, so each is an upper bound, and
64 is too: a suite just past its bar may be within it alone. 40 of the 64 stand 12 times or more above, which no load explains by itself.
`make expected-suites` reads the green runs that `hookrun.sh` keeps, which began on 2026-12-31, a day of high load, and the slow list's own lines; so it says 76 until quieter runs are kept.

**The rates**: `rates.sh`, processor seconds, the least of seven rounds, 2027-01-01T03:42Z, load 92 on 22 cores. They are in `expected-rates.tsv` and bear plan D7's table out. No quiet hour was waited for. A rate read high loosens the bar.
The one exception is git: a call that adds or commits took 0.019 s, and the table has one rate for all calls, 0.01 s. With 0.019 s for every call, three of the 64 are within their bars: `conflict-marker-hooks`, `feature-approval-hooks` and
`spec-commit-hooks`. None is in the three groups.

**How blind it was.** `step-estimate` has no tools and was shown the checklist's part, the kinds' names and the groups; `prompt-example.md` is one such prompt. No line was mended by hand. `step-sentence` reads the suites, whose
comments hold times; a line with a time in it is refused. One suite, `karo-guard`, was called unclear: whether its guard has to be compiled. The checklist now says that it stands built, and the suite was asked again.

**Are the cases all there?** In three suites the cases counted are the checks printed: `gate-hooks` 29 of 29, `listed-hooks` 8 of 8, `layout-world` 48 of 48. `karo-gate.5` has 231 for the 276 that S3276 counted. The large suites were not counted further.

**What to doubt.** A wait is 0.1 s and a question 0.001 s, both GUESSES. Where a shell library is what decides, as in `karo-gate.25` (0.13 s), a question is asked in a shell, and the estimator took it for one asked in a program: such a sum may be some ten times
too small. That suite stands 363 times above, so its place does not hang on it.

## The order

`order.tsv`, dearest first: what promotion would save a day if the suite took what it should, at the load it meets. It ranks; it promises nothing.

| group | tasks | suites | h a day |
|---|---|---|---|
| first | T10, T11 | karo-gate.13, finished-run-hooks, make-only-hooks, project-tools, escalation-hooks, review-gate, karo-gate.20, karo-gate.8, project-suites, context-cap-hooks | 4.1 |
| second | T12, T13 | parts.2, guard-log, readme-hooks, coordinator-hooks, guard-file-hooks, karo-gate.18, no-poll-hooks, karo-gate.16, karo-gate.17, main-tree-hooks | 2.1 |
| third | T14, T15 | karo-gate.4, karo-hook, karo-gate.23, review-round-hooks, idle-tests-hooks, builder-brief-hooks, discard-hooks, karo-gate.21, measure-hooks, builder-confine-hooks | 1.2 |
| their own tasks | T18, T22 | sync-with-main; karo-gate.5, karo-gate.6, karo-gate.25 | 3.6 |
| worked once by 535 T05 and T06, still past | F535.T23 | parts.3, land-tooling, karo-guard | 2.1 |
| left | none | the other 27 | 1.3 |

Out of the groups of 535 T09: `makefile-layout`, `karo-gate.1`, `clone-sync-hooks` and `state-sync`, all within their bars. `karo-gate.25` ran three times only, being new; at its shard's usual count it would cost some 0.5 h a day.

**Again**: `bash rates.sh <a kept build's directory>`, `make expected-suites`, `python3 order.py <start> [slow]`. `look.py` gives the look's figures.
