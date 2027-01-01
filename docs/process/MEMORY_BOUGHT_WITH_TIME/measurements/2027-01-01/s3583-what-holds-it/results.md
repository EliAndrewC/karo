# S3583: what the lane runner holds beside its kept logs, and the moves of tasks that ended owing something let go

Measured 2027-01-01, 16:25Z to 16:45Z, read-only on the live logs, repository and runner. Here 1 MB is 1,000,000 bytes. The live runner was not read with the change in it.

## The verdict

**Of the 110 MB that S3570 could not account for, some 45 are found and about 65 are not.** A probe that does the runner's reading sweeps held 164 MB live before the change,
where the two earlier probes together gave 153, and 191 MB resident in the middle of its looks, against the live runner's 263. So about 10 MB more is live, and
some 27 are freed memory, held while a sweep works. The other 65 or so belong to what the probe did not run, since those parts start and end agents: promotion's step,
the builders' ends and the repairs. Whether that is live or freed was not seen.

**The change lets 3,163 old lines of the lane's log go: the kept rows take 83.3 MB, where they took 89.4.** What is left of those lines grows by less than half as much a day.

## What holds it

| part, live | before, MB | now, MB |
| --- | ---: | ---: |
| the lane's log | 60.7 | 54.6 |
| the pool's log | 28.7 | 28.7 |
| what one ranking leaves | 71.3 | 76.6 |
| what a pick leaves beside it | 3.8 | 1.1 |
| together | 164.5 | 161.0 |

The two runs were 15 minutes and some commits of `staging` apart, and the second found a task to start where the first found none. So the last three rows are not to be read as the change's doing.

| the whole process | before | now |
| --- | ---: | ---: |
| resident after a trim, all sweeps done | 179 | 186 |
| resident in the middle of the looks (92 and 249, 0.2 s apart) | 191 | 197 |
| highest resident at a look | 214 | 239 |

- A sweep gives its freed memory back only as it ends. In between a ranking has 11 to 45 MB freed and still resident. After a trim some 15 to 25 MB stay, pieces too small to give back.
- Of the live data, 660,000 pieces of 32 bytes, 21 MB, are mostly the field names of the kept rows, each row with names of its own. Three texts of the standalone tasks' files take 7.7.

## What still grows

Old lines of run-list tasks (starts, ends, refusals, restart reviews and what was said of them), past the cut of three days, by each rule over the log as it stood then:

| logs as of | lines before | lines now | MB of text before | now |
| --- | ---: | ---: | ---: | ---: |
| 2026-12-26, its end | 2,368 | 932 | 1.15 | 0.29 |
| 2026-12-29, its end | 5,015 | 2,369 | 2.25 | 0.71 |
| 2027-01-01, 16:30Z | 6,636 | 3,455 | 2.89 | 1.05 |

That is 0.31 MB of text a day before and 0.13 now. Of the lines left 2,603 are ends, nearly all each task's last, which the daily review counts.

Hand-ins stay: 5,635 old ones, one a commit, none of them a repeat. Their readers ask whether a task or a commit was ever handed in, whatever its age. S3580 has their growth, 0.69 MB a day.

## The same answers

Over the whole log (69,325 lines) and over the rows kept of it, the builders at work (11), the repairs sent to one (0), the reviews' CONTINUEs still to be carried out (0) and the starts
with no end (11) were the same.

## How

- The probe: a test of `lane_dispatch`, not kept, in a development build. It turns on the kept logs and caps the arenas as a runner does, reads both logs, makes a ranking four times on one thread and a
  pick twice on another, asks the readers of the ends and the hand-ins once, and ranks again. After each it reads `mallinfo2` and `RssAnon`, trims, and reads `RssAnon` again; a thread beside it reads
  both every 0.2 s. One run before and one after.
- By size: a walk of the probe's own heap through `/proc/<pid>/mem`. The live runner's may not be read so.
- What grows: each rule written again as a script over the two logs cut back to the day. It gives 3,181 lines fewer, the probe 3,163.
