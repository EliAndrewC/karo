# The redraws that still showed nothing after S1248 (2026-12-31, S2378)

- `segment-blank.log` from 2026-12-27 to 2026-12-31T15:14Z: 8 blank redraws, each with a kept line 131 to 2,808 s old. In 7 the refresh still ran after
  about 200 ms, in 1 another held the lock. None had a line young enough to show.
- `failures.log` of this container (from 2026-12-29T14:15 local): 3 timeouts, one a day, and 1 empty answer.
- Making the line, `karo-gate lane segment` run ten times one after another at a load of 37 to 49: 4.09, 4.10, 4.30, 4.93, 4.97, 5.02, 6.00, 13.73, 17.39
  and 17.55 s, of which 2.6 to 10.7 s were processor time. A redraw waits 0.2 s for it, inside a limit of 0.5 s, so it never can end in time.
- `~/.claude/hooks/usage_cap.py` (changed 2026-12-30 23:20 local) reads the kept line itself, but in `<git common dir>/l7r-lane/`, which is `karo-lane/`
  since the move of 2026-12-29. `/karo/.git/l7r-lane` does not exist, so every redraw still starts the script.

The counts again: `make look-script SCRIPT=docs/process/STATUS_SEGMENT_KEPT/measurements/2026-12-31/s2378-old-line/count.sh ARGS=<from, in UTC>`.
