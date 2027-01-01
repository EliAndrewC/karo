# The hours booked to the watchdog's commands before they began (537 T10)

Measured 2026-12-31 from the event log (`.git/karo-events/*.jsonl`), by `starts.py 2026-12-24`, before the change.

| figure | the week from 2026-12-24 |
|---|---|
| hours booked to the watchdog's commands | 48.88 |
| of them, 26 filings (`task-add:start`) | 46.06 |
| of them, the watch itself (`run`, 2 lines) | 2.82 |
| median start of a filing made by hand, seconds | 0.274, of 1,201 |

None of these hours held work up: the watchdog stood watching beside it.

The fault was made again with the kept build: a program that waited 20 s under a make and then asked for `make plan-section`'s command had
`plan-section:start` logged as 21.0 s. The changed build was not run so, since a builder's tree builds no tool for a changed library; the
test `a_command_another_program_asked_begins_where_it_was_asked` has the same chains of processes.
