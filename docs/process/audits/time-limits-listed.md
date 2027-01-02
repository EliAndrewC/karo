---
kind: declined
title: no time limit is raised or dropped - every one listed, with what it stopped
for: RN-235, whether our timeouts were considered and whether they do more harm than good (standalone S1640)
measured: 2026-12-25
measurement: docs/records/measurements/2026-12-25/standalone-s1640-time-limits/results.md - 395 time values listed, 235 of the 335 Rust ones marked a guess; stops counted from the event log and the lane's log of 30 days and the transcripts of 14: 123 guard builds cut at 600 s, 111 of them followed by a finished build; 11 filings refused at 120 s; 8 silent builders ended, 7 of them finished
command: bash docs/records/measurements/2026-12-25/standalone-s1640-time-limits/list.sh lists the values; count.sh beside it counts the stops the transcripts tell of
falsifier: a limit not in the tables that stops working things, or one listed as not seen that does
threshold: ten stops of working things in a week by one limit (GUESS)
cost: none, nothing runs of itself
last-audited: 2026-12-25
cadence-days: 90
---

Decided: no value is moved. A limit that stops work still going has its cause looked for (`FAULT_FIXED_AT_ITS_CAUSE.limit_not_raised`), and
the cause found three times is a clock that also counts time spent waiting in line. It is mended for the guard's build (527 T73) and the
hook suites (527 T07); the lock on a build directory is S1725. The lock of `make task-add` is held while the checks run: S1142 and S1485. The limit on a silent builder ended one that waited on purpose: S1726. The
values that say nothing of their source: S1727.

Not taken: a longer slice than 170 s for a builder's checks. The slice loses no work where the check runs on by itself, and Claude Code
moves the call at 180 s whatever we set.
