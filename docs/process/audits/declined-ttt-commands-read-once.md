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

Two things cost more, each about 22% of the instructions: finding each task's transcripts (`Index::of`, filed as F534.T18), and reading the
event logs' days (`machine_load::ran::stretches`), which the report needs.
