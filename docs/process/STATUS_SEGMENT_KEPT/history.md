## Made at each redraw, or kept and refreshed (2026-12-06, 470 T162)

- **Weighed**: the line made inside the redraw, against the last one shown while a new one is made.
- **Taken**: `kept_line_shown`, `refresh_beside`, `stale_not_shown` and `waits_when_empty`. The GM reported the gaps:
  `specs/503-top-level-tidy/rulings-2026-12-06.md`. Making the line had taken 92 to 429 ms at a moderate load, and 26 redraws had run
  past the limit in 13 minutes.
- **Rejected**: a program that stays running and refreshes every few seconds: it would use the processor whether or not anyone is
  looking.
- **Reopens**: the GM reading a line as wrong that a refresh had already put right.

## A gap with no cause given (2026-12-06, 470 T169)

- **Weighed**: gaps known only by the status program's own log, against a line that says why.
- **Taken**: `blank_logged`.
- **Reopens**: a gap whose cause the log does not tell.

## A mechanism with an audit entry, or a decision (2026-12-23, 503 T43)

- **Weighed**: the audit entry alone, against a decision the code cites.
- **Taken**: a decision (503 request.md, 2026-12-22).
- **Reopens**: the timeouts still counted below, whose cause has not been looked for.
- **Measurements**: the redraws that still run out of time
  - `2026-12-23T17-31-51Z`: 1,220 since 2026-12-17, 423 of them on 2026-12-22, so the gaps have not ended

## A builder that asked the session something: empty, or waiting (2026-12-24, the GM, 2:30 PM ET; in no task, the commit that adds this entry)

- **Weighed**: (his words stand in the message of the commit that adds this entry) the tree shown as empty at once, as waiting at once, or as waiting once the question has stood.
- **Rejected**: empty: light3 (524 T90) was shown so for 20 minutes while a round arbiter ruled on its question. Waiting at once: it
  would show a fault where there is none.
- **Taken**: `asking_not_empty`.
- **Reopens**: a question that stood past the bound and that the line did not name.

## The kept line read through the gate, or by the script (2026-12-26, S1248)

- **Weighed**: a further attempt after 470 T162, not enough because it took the making of the line out of the redraw and left the start
  of the gate in it: the script asking the gate for the kept line, against the script reading the file itself.
- **Taken**: `kept_line_shown`, read by the script, and `refresh_beside`, started by it. The file has a second line, the time the first
  was made, since the shell cannot ask a file's age without starting a program. The gate is asked only where no line may be shown.
- **Rejected**: a longer wait in the status program: it is a file of the GM's own, outside this repository, and a longer wait hides the
  cause.
- **Reopens**: any timeout in the day S2031 counts. That they end is not shown: in 2 of 39 redraws the shell alone took more than half a
  second to start, which no script can mend.
- **Measurements**: where the half second went, and the old script against the new
  - `2026-12-26T20-46-43Z`: 153 timeouts on 2026-12-25. Of 39 redraws taken apart, 4 passed 0.5 s; in 3 the gate and its refresh took
    507 to 642 ms. By turns, the middle run fell from 54 to 23 ms, and 1 of 111 old runs and none of 112 new ones passed 0.5 s, too few
    to tell the two apart on that

## The timeouts left, and who can end them (2026-12-28, S2031)

- **Weighed**: a further attempt after 470 T162 and S1248, not enough because the shell's own start still stands in the redraw: leaving
  it so, against the status program reading the kept line itself, with no script waited for.
- **Taken**: `kept_line_shown` stands as S1248 wrote it. For the program: a patch, tried on a copy alone. The file is the GM's and every
  project's, so S2238 asks them. How far S1248 lowered the count is not shown: no day of builder load could be read, since a new
  container came without the older log.
- **Reopens**: the count of a loaded day that S2238 takes.
- **Measurements**: what the log held after S1248
  - `2026-12-28T03-46-26Z`: 3 timeouts in 16.8 hours, 2.0 of them at a load of 20 or more, against 153 on 2026-12-25 with 17.2 such
    hours. Two fell at load 57 and 36, and nothing shows the kept line as too old then. The third followed a line 2,808 s old, which
    the patch would not mend

## An answer given, or a named event waited for (2026-12-28, S1930)

- **Weighed**: a further attempt after `asking_not_empty` (2026-12-24), not enough because it read a question as open until the next brief:
  that, against a question ended by the session's answer.
- **Rejected**: by a new brief alone: on 2026-12-26 b12 (S1911) had its answer at 8:11 AM ET and stood as `waiting for an answer` at 8:25,
  when the GM asked why; the work waited for the shared tools to be built.
- **Taken**: `answered_waits`. A report held off with no time or landing named still asks, since nothing it waits for would come.
- **Reopens**: a tree named as waiting that nothing takes up.

## A wait read as a hand-in, and what an empty tree is called (2026-12-29, S2848)

- **Weighed**: a further attempt after `answered_waits` (S1930), not enough for a plain bug in what it reads: b7's report (S2839) named the
  landing it waits for (`until S2834 lands`) and said `not handed in: ...`, which the runner read as `handed in:`. It logged no hold,
  noted `handed in, nothing owed`, and would have left the tree so once S2834 landed.
- **Taken**: `answered_waits` unchanged. The runner's two readings of a STATE ask one function, which tells `not handed in` apart; the hold
  it then logs ends at the landing, and the task is briefed again in its tree (`POOL_TREES_KEPT_BUSY.too_early_held_off`).
  `empty_says_why`: the GM, 2026-12-29: "I don't understand what showing me that B7 is empty is doing if there's not a builder associated
  with it".
- **Rejected**: the report's STATE quoted on the line: it runs to 240 characters. `make lane` and the report hold it.
- **Reopens**: a tree named under `no builder` whose report names a landing or a time it waits for.
- **Measurements**: the new reading over every report in `.git/l7r-reports`
  - `2026-12-29`: of 4,829 whose STATE holds `handed in:`, one is now held off, S2839's, and no finished task is. 49 said in words that they
    had not handed in and were read as if they had; all 49 are read right

## An old line shown with its age, or nothing till a new one is made (2026-12-31, S2378, `kept_line_shown`, `stale_not_shown`)

- **Weighed**: a further attempt after 470 T162, S1248 and S2031, not enough because each left the redraw waiting 0.2 s for a new line where the
  kept one was past `STALE`. **The cause**: a redraw that waits for work whose time it cannot bound. After a pause in redraws the line is always
  old, and making one took 4 to 17 s, so each return showed nothing.
- **Taken**: the script prints the old line with its age before it, `(23 min old)`, and starts the refresh beside it. The age does what
  hiding the line was for: it is not taken for the state of now. A refresh that keeps failing now shows as an age that grows.
- **Rejected**: a longer wait: the status program ends the script at 0.5 s. The line kept fresh by a program that always runs: rejected by 470
  T162, and it would cost 3 s of processor time or more at each making. Making it faster alone: it would need to be 20 times faster under load.
- **Measurements**: `measurements/2026-12-31/s2378-old-line/results.md`.
- **Reopens**: a blank redraw while a line is kept, or the GM reading an old line as the state of now.

## One making of the line reads each thing fewer times (2026-12-31, S3313, `refresh_beside`)

- **Weighed**: a further attempt after 470 T162, S1248 and S2378, not enough because each moved the making of the line out of the redraw and
  left its cost. **The cause**: one line ranks the queue and reads 80 MB of logs, and asked some of it several times over.
- **Taken**: one memo `Scope` over `fields`; `early::standing` kept in it by the minute; each feature's ticked ids read once in `landed_given`;
  only the asked commits' keys built in `held_and_subjects`. 6 percent fewer instructions, too little to end the slowness: the rest is S3318.
- **Rejected**: a longer `FRESH`: it cuts the makings and leaves each as slow, and every part of the line older.
- **Measurements**: `measurements/2026-12-31/s3313-making/results.md`.
- **Reopens**: the line showing a held-off task's state that the lane log had already changed.

## What one making works out is given again while nothing it was read from moved (2026-12-31, S3318, `refresh_beside`)

- **Weighed**: a further attempt after 470 T162, S1248, S2378 and S3313, not enough because a case was left: S3313 took out what one making asks
  twice, and left each making to start from nothing. **The cause**: a new process parses the logs and works out the queues whether or not
  anything moved, and in 3 of 4 spans of 15 s nothing had.
- **Taken**: `segment/reused.rs`: the stages' queues, the builders outside the count and the held-off tasks are kept with a print of what they
  are read from (the lines of both logs by `kept_file::mark`, the refs, the program), 120 s at most (`KEPT_S`, a GUESS). The queued count
  is dropped by the same mark of the pool's log, no longer by its size. A making with nothing moved takes a third of the processor time.
- **Rejected**: a longer `FRESH`: it leaves each making as slow and every part of the line older (S3313). A print of the logs by size: the
  lane's runners write lines at each step that no queue is read from.
- **Measurements**: `measurements/2026-12-31/s3318-reused/results.md`.
- **Reopens**: the line naming a queue that `make lane` does not, or makings after a move being most of them: those are no faster.

## Each part of the line reads its own lines of the log's end (2026-12-31, S3349, `refresh_beside`)

- **Weighed**: a further attempt after 470 T162, S1248, S2378, S3313 and S3318, not enough because a case was left, which S3318 named: what
  is read of the log's end at each making. **The cause**: one text for three parts went back to the oldest line any of them needs. With
  validation held that was 10.7 MB, so the last 4, 8 and 16 MB were read in turn, and each part searched all of the last.
- **Taken**: promotion, validation and the conflict of main's merge each read their own lines by the kept index (`kept_file::text_kept_back`),
  back to their own newest. A making with nothing moved takes a third of the processor time it took with S3318.
- **Rejected**: the three parts' answers kept as S3318 keeps the queues: they are read from the repairs, the processes and the clock too,
  so a print of them would have to cover all of those, and the search would come back at each move. Not measured.
- **Measurements**: `measurements/2026-12-31/s3349-own-lines/results.md`.
- **Reopens**: a `since` seen to be too late, a change having entered its snapshot more than `LOG_END` back; or a line that names no stage at
  work where `make lane` does.

## A tree between two builders is not named, and an end is never called a death (2026-12-31, S3361, `empty_says_why`)

- **Weighed**: a first attempt at this trouble, which S2848 brought with the words `its builder died`. The GM, 2026-12-31: "I've also never seen
  this before: `(no builder: S3353 in b2 (its builder died))`  What happened?" **The cause**: the line knew a run-list builder's end only from
  the runner's `run-ended`, written after the next builder's start. Until the next brief it judged by the old one, and the runner had by
  then moved the report aside.
- **Taken**: the builder's own stop in the pool's log is read too: quiet for `stopped::GRACE_S` after it, and past that `ended`, never `died`.
- **Rejected**: a longer quiet after a brief, which the task asked for: that quiet stood already, and the gap lies before the brief.
- **Measurements**: `measurements/2026-12-31/s3361-handover/results.md`.
- **Reopens**: `its builder died` said of a builder with a recorded stop, or a tree left out for longer than the grace with nobody in it.

## A line made afresh asks git of the hand-ins that wait, not of all there were (2027-01-01, S3360, `refresh_beside`)

- **Weighed**: a further attempt after 470 T162, S1248, S2378, S3313, S3318 and S3349, not enough because a case was left, which S3318 named:
  a making after a line that its queues are read from. **The cause**: not the parse of the logs, as the task had it. The queues asked git of
  5,731 commits to find 300 waiting, the queued count had the hand-ins' messages printed twice, and `karo_os::known::keep` searched that
  answer once for each commit asked: 5.92 of a making's 13.80 billion instructions.
- **Taken**: the logs and refs say first which hand-ins wait, and git is asked of those alone; a standalone task is read as ticked by its
  file's folder; the messages are read once a count; an answer too long to keep is not searched.
- **Rejected**: a print of its own for each kept answer: a hand-in moves every one of them, and the work stays as it was when made.
- **Measurements**: `measurements/2027-01-01/s3360-waiting-alone/results.md`. The new program is not timed.
- **Reopens**: the line naming a queue that `make lane` does not, or a making with nothing kept still above 7 processor seconds.
