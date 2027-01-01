---
kind: declined
title: keep what make ttt reads of each builder's command, in place of reading it again for each question
for: F534.T16, whose own condition was "time that first, and leave it as it is where it is a few seconds"
measured: 2027-01-01
measurement: specs/open/features/534-validation-back-on/measurements/2027-01-01/callgrind-ttt-telling/ (run.txt, inclusive.txt, self.txt) - the optimized build of d0a7fd9a29 on 2026-12-24T00:00Z to 12:00Z, 59 tasks, 49.2 thousand million instructions, 14.0% of them story::stretches, which tells the tasks from their commands; the same report timed twice at a load of 35 to 46 took 39.5 and 34.2 s by the clock, 19.3 and 18.9 s of user processor time
command: make callgrind CMD="measure ttt --root . --since 2026-12-24T00:00Z --until 2026-12-24T12:00Z" REF=develop FOR=F534 SLUG=ttt-telling TOP=120
falsifier: what would reopen it - the same command showing story::stretches as a large part of the report again
threshold: 30% of the instructions (GUESS)
cost: none: nothing was built
last-audited: 2027-01-01
cadence-days: 90
---

In the unoptimized build the telling of the tasks was 36 of 81 s of processor time. Optimized, `story::stretches` is about 2.6 s of 19 s (its
share of the instructions laid on the time, an estimate), and `bare` and `parts`, which cut a command up and are asked again and again, about 1.3 s
together. That is the most that keeping their answers could save. The tasks are told eight at a time, so the wait would shorten by a few tenths
of a second where the processors are free, in a report asked for about once a day (GUESS). A store of answers, or a parsed command handed through a
dozen functions, is not worth a change of its own; F534.T18, which mends a larger cost of the same report, weighs it again beside that.

**F534.T18, 2027-01-01: still no store, two cheap looks instead.** `hands` and `only_brings` cut a command up only where it holds `builder-done`. Counted by
`make callgrind` on 2026-12-24T00:00Z to 03:00Z, old and new code, both unoptimized, the report the same byte for byte
(`specs/open/features/534-validation-back-on/measurements/2027-01-01/callgrind-ttt-by-folder/`, old `bin-e0d33661cf`, new `bin-798133d50c`), in thousand
million instructions: `bare` 2.83 to 2.03, `parts` 2.99 to 1.98, `hands` 3.09 to 1.20; `Index::of`, with the making of its list by folder, 1.80 to
0.20; the whole report 159.8 to 157.2. The new program also looked for the word `make` first in `targets`, whose own cost rose from 2.01 to 2.32: that
look was taken out afterwards and the whole not counted again. The optimized build of the new code is not measured: a builder's tree builds none.

Two things cost more in the profile above, each about 22% of the instructions: finding each task's transcripts (`Index::of`, mended by F534.T18), and reading the
event logs' days (`machine_load::ran::stretches`), which the report needs.
