# How often a builder has held its place for hours (S1645, 2027-01-02)

Command: `bash count.sh /karo/.git/karo-lane 2027-01-02T09:02:30Z`. A run is the time its output file's name bears to that file's last
write; the lane's log alone has the end over 5 minutes late for 77 runs, its runner being down. Left out: builders started by hand as a
session's own helpers, and all before 2026-12-13, when the runner began to start them.

- **The count RN-084 owes**: 77 of 4,288 runs from 2026-12-13 to 2027-01-02 passed 2 hours (1.8%), 15 passed 3, the longest 7.3 hours. Of 3,495 tasks,
  124 took 2 hours or more over all their builders, 22 took 4.
- **The bound, by kind of brief**: the 95th in 100, up to the next half hour. It is 90 minutes for a fix (95th 81 minutes, 4,004 runs), a measurement (74, 45 runs), a closing half
  (88, 34 runs) and a batch's fix-up (63, 22 runs), and 150 for a build half (127, 52 runs). 131 runs of no kind on record: 81. The GM's own case,
  468 T213, was found at 103 minutes. 165 runs passed their bound (3.8%): 156 fixes, 2 measurements, 1 of each half, 5 of no kind.
- **Likely to go past**: a run whose task's earlier builders already took its bound passed it 25 times in 73 (34%); any other 140 times in 4,215 (3.3%).
- **What it adds** (RN-085): over the last 7 days (2026-12-27 to 2027-01-02) 56 notices, 8 a day, beside 86 to 175 wakes given to the desk's helpers
  on a full day. About one helper's report in twelve wakes the session (`SESSION:` in 80 of 981, 2026-12-26 to 2027-01-02, by the `desk`
  lines of `watchdog.jsonl`), so about two turns of the session in three days. Promotion's repairs are not in these counts.

`output.txt` is what the command printed. `flags.py` is the count for the looks after the landing.
