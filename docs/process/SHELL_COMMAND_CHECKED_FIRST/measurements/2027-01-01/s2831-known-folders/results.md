# What the refused searches of the whole disk sought, and where it stood (S2831, 2027-01-01)

The 127 refusals of 2026-12-29 to 2027-01-01T13:25Z, by `make guard-log GUARD=shell-check SINCE=2026-12-29 FULL=1`: 41, 22, 42 and 22 a day.

- Form: 124 are a `find /` with its tests after it, 3 a `du`. Most are one clause of a longer command, all of which was refused.
- Where the 127 names they gave stand, by one listing of the disk's folders at 13:40Z (lower bound: `~/.claude` was not wholly listed): of
  the folders `.git`, `.tooling`, `/tmp` and the builds, within 2 levels 65, 3: 80, 4: 96, 5: 99, 6: 101. 13 more are files git tracks; the
  rest had gone or never were.
- The place the refusal named for a log, `.git/[bl]*`, held `builder-pool.log` but none of the folders called `karo-*` since 2026-12-29:
  `karo-lane`, `karo-events`, `karo-handoffs`, `karo-reports`.
- Replay of all 127 through the new code: 124 run over the known folders, 3 stay refused.
- 46 of the 124 then run: 31 found something (some of the files were gone by then), median 1.9 s. The longest, 9 to 33 s, each had
  a `-maxdepth` of 6 to 8 of its own, which the code therefore takes out; they were not timed again.

`count.sh` prints the day's figures for the looks: 35.5 refused a day before, 0 run whole by the escape.
