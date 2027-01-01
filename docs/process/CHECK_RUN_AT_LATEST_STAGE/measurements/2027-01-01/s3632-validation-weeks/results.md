# What validation was the first to find in crates that a batch did not change (S3632, 2027-01-01)

Load this file when: you ask whether the tests of crates built on a changed one stand at the right stage, or what `make validation-report` says week by week.

**Answer.** In the 24 days that validation ran (2026-11-28 to 2026-12-22, 684 batches) 41 crates were first red in a batch: 25 that the batch itself changed, 9 built on one that it changed, 3 neither,
and 4 whose commits git no longer has. The nine came in eight batches, and `main` moved 6 h 24 min after them, added up, other reds being mended in the same time. Testing such crates at every promotion of those
days would have taken some 190 hours of builds and tests, added up: reckoned by the reader of this record from a sample of 602 promotions (`read-by-another.md`), not timed and not made again by its author.

**What follows.** The tests stay at validation: the minutes spared outweigh the mending many times over. But the first of the four weeks, with 4, was over the threshold of its time, more than 3 a week, and the next, with 3, would be
over today's, more than 1. They do not reopen the rule, since all nine came before 2026-12-26, when S1991 made promotion test the crates that name what a change altered. Whether that pick would have held them was not tried, and no validation has run since, so the rule's real
trial is the first weeks after validation is switched on again.

**What the nine were**, by the failing tests in the kept logs. Three wait for a time to pass and may have failed by chance: `rustc` in lane-50 and lane-632, `measure` in lane-257. One reads the whole tree: `land` in lane-587. Five
test what the crate does: `land` in lane-27 and lane-345, `plan` in lane-39 and lane-333, `arbiter` in lane-50.

**What it cannot say.** The report does not read why a crate was red. A crate that did not compile is not counted: the log names no crate for such a run. Until 2026-12-23 the builders ran these tests themselves, so most such
breaks were met before a batch, and the count is kind to the rule. The minutes spared are reckoned in the report only from 2026-12-24 on, when the 23.9 crates a promotion were counted: there were 80 to 97 crates then, and 36 or 37
until 2026-12-17.

**How it was got.** `make validation-report SINCE=2026-12-16T00:00:00Z UNTIL=2026-12-26T00:00:00Z`, by this task's own build, the two tables below being its text. Its first form read the `run` lines alone and found 33 crates, 6 of them built on
a changed one; the reader found three more, in the logs of the runs made beside a batch's review, which the report reads now. The two scripts, written apart, agree on the nine, on the eight batches and on the runs to land.

**The small text checks and the guard messages (RN-175)**, by the same script over the units of the red runs, each batch counted once: a process decision's files or citations 73 batches, a page's size 14,
`spec-lint` 12, a guard's message 6 (lane-45, 85, 89, 95, 429, 628; five of these asked for a review that 534 T03 has since taken away). The first two run in `make builder-checks` now and compile nothing. The guard
messages need the guards' suites, whose place is promotion and the changed guard's builder. `spec-lint` stays at validation and the push: it
reads the documents of open features, which no crate's tests or builds use, and `earlier_only_if_develop_breaks` asks for a count of breaks of `develop` before a check moves; none was made here. Nothing here asks for another stage.

```text
WEEK BY WEEK, back from the end, whatever stretch was asked. main stood still: the hours in which nothing validated had reached it for over two, and the longest such wait by the week's end; off: how many of them validation was switched off. refusals: changes put out of a batch
week to | reached main of ended | runs to land | refusals a batch | main stood still h | longest h | off h
2026-12-26T00:00:00Z | 18 of 48 | 2.1 | 0.1 | 157.4 | 112.9 | 76.6
2026-12-19T00:00:00Z | 97 of 195 | 2.1 | 0.16 | 119.6 | 30.3 | 2.7
2026-12-12T00:00:00Z | 123 of 240 | 1.8 | 0.23 | 96.7 | 23.9 | 2.2
2026-12-05T00:00:00Z | 90 of 199 | 1.8 | 0.29 | 124.4 | 19.1 | 10.4

CRATES WHOSE TESTS WERE RED IN A BATCH AND NOT IN THE ONE BEFORE, by what the batch changed: the crate itself; one it is built on, whose tests promotion leaves out; or neither. Why each was red is not read, so a chance failure counts; one that did not compile is not here, since the log names no crate for it. mending: from the red to the next time main moved, at most, since other reds were mended in it. spared: promotion's runs since 2026-12-24, when that was measured, at 9.3 minutes each for the tests left out, added up, reckoned and not timed
week to | changed itself | built on a changed one | neither | git no longer has it | mending | spared
2026-12-26T00:00:00Z | 7 | 1 | 0 | 0 | 1 h 0 min | 48 h 24 min in 312 runs
2026-12-19T00:00:00Z | 10 | 1 | 1 | 0 | 1 h 33 min | -
2026-12-12T00:00:00Z | 4 | 3 | 1 | 0 | 1 h 59 min | -
2026-12-05T00:00:00Z | 4 | 4 | 1 | 4 | 1 h 52 min | -
lane-632 2026-12-21T04:19:12Z: rust/gate/crates/rustc, built on a changed one, 1 h 0 min until main moved
lane-412 2026-12-12T06:33:59Z: rust/gate/crates/rustc, neither, 3 min 0 s until main moved
lane-587 2026-12-18T15:26:07Z: rust/gate/crates/land, built on a changed one, 1 h 33 min until main moved
lane-257 2026-12-07T03:44:13Z: rust/gate/crates/measure, built on a changed one, 26 min 55 s until main moved
lane-311 2026-12-08T07:46:00Z: rust/gate/crates/land, neither, 2 h 37 min until main moved
lane-333 2026-12-08T21:16:47Z: rust/gate/crates/plan, built on a changed one, 1 h 11 min until main moved
lane-345 2026-12-09T01:26:10Z: rust/gate/crates/land, built on a changed one, 21 min 3 s until main moved
462-1 2026-11-28T02:54:14Z: rust/guard, not known, 8 min 20 s until main moved
461-4 2026-11-28T11:33:17Z: rust/gate/crates/bundle, not known, 8 min 37 s until main moved
461-4 2026-11-28T11:33:17Z: rust/gate/crates/lane, not known, 8 min 37 s until main moved
461-13 2026-11-28T17:44:18Z: rust/gate/crates/task, not known, 13 min 4 s until main moved
lane-27 2026-11-30T02:55:38Z: rust/gate/crates/land, built on a changed one, 28 min 50 s until main moved
lane-39 2026-11-30T09:41:11Z: rust/gate/crates/plan, built on a changed one, 1 h 11 min until main moved
lane-50 2026-12-01T05:41:34Z: rust/gate/crates/arbiter, built on a changed one, 12 min 16 s until main moved
lane-50 2026-12-01T05:41:34Z: rust/gate/crates/rustc, built on a changed one, 12 min 16 s until main moved
lane-99 2026-12-02T15:27:55Z: rust/gate/crates/lane, neither, 2 h 5 min until main moved
```
