## The table of trades comes here (2026-12-26, 503 T66)

- **Weighed**: the table left in the engine's guide, which is going, against in this decision's reasons.
- **Taken**: here, where `undoing_put_to_gm` sends its reader. The trades that went with the Python engine are left out: the stitch's child, the
  maps drawn at once after a landing, and the test workers.
- **Reopens**: the figures measured again on today's renderer.

## Fast, or fit to share (2026-09-07)

- **Weighed**: a full run made as fast as one session could have it, against one that several sessions can run side by side.
- **Taken**: `slower_is_fine`. The GM asked for both a short run and no overload: `specs/503-top-level-tidy/rulings-2026-09-07.md`.
- **Reopens**: the sessions moved to machines of their own.

## Three tiles at once (2026-10-04, 324)

- **Weighed**: every tile at once, against a cap.
- **Taken**: `width_measured` and `undoing_put_to_gm`. The GM accepted the slower render:
  `specs/503-top-level-tidy/rulings-2026-10-04.md`.
- **Rejected**: the count chosen at launch from the machine's load, which changes too fast to be read once.
- **Rejected**: a finer grid of tiles (2026-10-05, 326): it saved 10 to 20 MB more, and each one broke the bound of 3.81 s on a render, 324's
  mean of 3.41 s and 0.4 s more (`specs/326-tile-clip/spec.md`, SC-002).
- **Reopens**: a render's peak that no longer rises with the tiles at once.

## A table in the engine's guide, or a decision (2026-12-23, 503 T43)

- **Weighed**: the trades left in a table, against a decision the settings cite.
- **Taken**: a decision (503 request.md, 2026-12-22).
- **Rejected**: the table alone: a ruling kept outside the process decisions is a second way of tracking what was decided, by whom and why
  (the same request, about 10:45 AM). The table stays, for its figures.
- **Reopens**: the memory limit raised well past what the sessions use together.
- **Measurements**: the setting as it stands
  - `2026-12-23T17-31-51Z`: `TILE_WORKERS` is 3, as first measured (324)

## The record's heavy commands, all at once or in turn (2026-12-23, 511 T04 and T93; placed 2026-12-24, 524 T63)

- **Weighed**: how check bundles started together are kept from filling the memory. On 2026-12-23 seven, of 208 to 228 MB each, started
  within a minute, and three processes were killed (`docs/process/audits/record-places.md`).
- **Weighed**: which decision owns it: this one, `MEASURED_MAX_BUILDERS`, `WAIT_BOUNDED_BY_PRODUCER` and `RECORD_CHECKS_OWED_BY_WORDS`.
- **Weighed**: a wait with no end for every caller, against one that ends for a landing.
- **Taken**: `record_takes_turns`, here: the same rule, time given up for memory, at another place.
- **Taken**: a landing's wait ends at 900 s, a GUESS (`docs/process/audits/record-places.md`); `why.md` has the reason, under
  `record_takes_turns`.
- **Rejected**: a `make` put on the research sessions' PATH, the stopgap of 2026-12-22: it held only the calls whose session's PATH named
  it, and said nothing of the wait.
- **Rejected**: `MEASURED_MAX_BUILDERS`: it sets how many builders work at once, by what lands; the record's commands are no builders.
- **Rejected**: `WAIT_BOUNDED_BY_PRODUCER`: it bounds a session's shell loops, by whether their writer lives.
- **Rejected**: `RECORD_CHECKS_OWED_BY_WORDS`: which checks are owed does not change with how many run at once.
- **Reopens**: a process killed for memory while the places are held, or a landing's wait that reaches its end.

## One search model for the machine (2026-12-22, 501 T97 and 502 T27; placed 2026-12-25, 528 T59)

- **Weighed**: a model for each search, one search at a time behind a lock, or one model that answers every search. A model held 1.13 GB
  for a question and 1.34 GB for a batch of 8 passages, and the guard on memory killed a copy on 2026-12-21 and on 2026-12-22.
- **Weighed**: which decision owns it: this one, `MEASURED_MAX_BUILDERS`, `COMPILER_PLACES_SHARED`, or an ident of its own.
- **Taken**: `search_model_one`, here: time given up for memory, as `record_takes_turns` does. The count of 1 is the GM's
  (`specs/501-lane-builder-followups-8/request.md`, "2026-12-22: several research sessions at once, the archive search one at a time").
- **Rejected**: the lock round the whole search: one search held it for 1,260 s while its tree waited to compile, and no other tree could
  search.
- **Rejected**: `MEASURED_MAX_BUILDERS`: it counts builders, by what lands. `COMPILER_PLACES_SHARED`: it rations compilers, and would stand
  unchanged with two models.
- **Reopens**: the model's memory falls under what one of the record's heavy commands holds.

## Tools that wait give their freed memory back (2026-12-22, 502 T26; placed 2026-12-25, 528 T59)

- **Weighed**: freed memory left with the tool that waits, against given back first. Over 40 s on 2026-12-22 our own tools held about 2.4
  of the 7.6 GiB in use, most of them waiting; a test run's parent held 318 MB with 13 MB of it live.
- **Taken**: `waiting_gives_memory_back`, here: a little time at each wait for memory the others need.
- **Rejected**: `MEASURED_MAX_BUILDERS` as its owner: the count could stay as it is with or without this.
- **Reopens**: the looks at a program's start are measured to cost more than a hundredth of a landed task's time, over the last 50 (a GUESS).

## The search's model waits for room in memory (2026-12-26, S1305)

- **Weighed**: a further attempt after 501 T97 and 502 T27, not enough because the rule was too loose: it counts the models and never asks what
  is free. The one model loaded whatever is free, against a wait for room.
- **Taken**: `search_model_room`, here. In the samples of 2026-12-22 to 26 there was no room 23% of the time: half of those spells were over in
  32 s and nine in ten in 3 minutes, the longest lasting 6.3 h, in the night of the 22nd. Of ten of the 15 kills
  looked at, five had no room before the load.
- **Rejected**: 4,096 MiB, which would have been short 35% of the time.
- **Rejected**: the free memory as the landing's test workers read it, which counts the file cache as in use.
- **Reopens**: the guard on memory kills the server again, more than once in a week (a GUESS).

## A place is unlocked by name when it is let go (2026-12-26, S1609)

- **Weighed**: a further attempt after 463 T104, 464 T22 and 477 T403, not enough because other: each had one taker wait until the lock
  was free, and the lock still outlived its holder. A child another thread is starting has a copy of the lock's open file until its
  exec, and the lock lasts as long as any copy. With children starting beside it, 290 of 3,000 places let go read as held at the next look.
- **Taken**: `l7r_os::tool::Held`, which unlocks for every copy when it is dropped, for the places of `record_takes_turns` and the backup
  push's lock. None of 3,000 then read as held.
- **Rejected**: the test loosened to allow more looks: the wait on a place no one holds is real, a second at each look.
- **Reopens**: a place no command holds is read as held.

## A script an agent writes for itself is held to 1 GiB (2027-01-01, S3504, `own_script_bounded`)

- **Weighed**: a further attempt after S1119, not enough because a case was left: its 2.5 GiB bound reached the light builders alone
  (`rust/gate/crates/lane_dispatch/src/dispatch/capped.rs`), and the helper of 2027-01-01T06:09Z was none. **The cause**: nothing such a
  script runs under has a limit of its own, and that one kept whole transcripts in memory.
- **Taken**: `scripts/gates/placed/own-script`, in the folder that stands first on the `PATH` of every session the lane starts and of a replay's runs, and
  `scripts/hooks/karo-hook` puts it there for a session started by hand. In a project without our scripts it is the kept build's folder. A notice names the way by lines (`own_script.rs`), and `make words-said`
  is that way for what was said, which no target searched.
- **Rejected**: a guard that refuses a command by its text: whether a script reads a file whole is not to be seen there, and a replay has no guard.
- **Rejected**: the notice printed by the wrapper: it would have to stand between the script and its error stream, and the last lines
  could be lost when the call ends.
- **Rejected**: 2.5 GiB for all: two such scripts at once are half of the memory that all containers share.
- **Measurements**: `measurements/2027-01-01/s3504-own-scripts/results.md`.
- **Reopens**: memguard ends an agent's own python or node again, or agents are told of the bound more than three times a day in one tree.

## The runner keeps less of its logs (2027-01-01, S1003)

- **Weighed**: a further attempt after 477 T732, 477 T733 and 82e6f0ea1a, not enough because a case was left: the lane's runner keeps its two logs parsed, and every line of their history with them: 226.5 MB of heap on 2027-01-01.
- **Taken**: four long lists of names stand beside the rows, each name once, and a finished check's lines more than a week older than the
  log's end are not kept (`rust/guard/shared/lane/src/lane_log/tail/slim.rs`): 143.9 MB. The week (`OLD_S`) is a GUESS, changed there.
  The lines of tasks and repairs still grow with the history (S3569).
- **Rejected**: the old lines moved to a dated file: many other readers read the log whole, and the session's read mark is an offset into it.
- **Rejected**: rows of a type of their own: over a hundred places read them as they are.
- **Measurements**: `measurements/2027-01-01/s1003-kept-rows/results.md`.
- **Reopens**: S3570 reads a runner at more than 100 MB two hours after its start (a GUESS), or memguard ends one.

## The runner lets go of settled work's lines (2027-01-01, S3569)

- **Weighed**: a further attempt after S1003, not enough because a case was left: it cut finished checks by age, and the lines of tasks, repairs, batches
  and holds stayed for good, since readers ask the last of each whatever its age: 143.9 MB of heap.
- **Taken**: past the cut, a line goes where a later line of the same log closes what it speaks of (`rust/guard/shared/lane/src/lane_log/tail/slim/settled.rs`), and the cut stands three
  days back in place of seven (`OLD_S` in `slim.rs`, a GUESS, changed there): 96.4 MB.
- **Rejected**: an age alone: the daily review counts finished tasks over 14 days, and a hold or a repair can stand longer than any margin.
- **Rejected**: the old hand-ins: whether one is superseded or on `main` is asked of every hand-in of the log.
- **Measurements**: `measurements/2027-01-01/s3569-settled-rows/results.md`.
- **Reopens**: S3570 reads a runner at more than 100 MB two hours after its start (a GUESS), or a reader asks a line that is gone.

## The runner keeps one copy of what its ranking reads (2027-01-01, S3469)

- **Weighed**: a further attempt after S1003, not enough because a case was left: it weighed the kept logs alone. With it live the runner
  held 274 to 374 MB, and one ranking left 125 MB beside the logs, in stores that outlive it.
- **Taken**: three copies given up: the logs' lines that an idle hold is asked of are the kept rows, a task file's text is not kept for the few
  rulings there are, and the thread that makes the ranking for another keeps none itself. A ranking leaves 66 MB.
- **Rejected**: the stores emptied between batches: a ranking is made every 30 s, so each would read and parse them all again.
- **Measurements**: `measurements/2027-01-01/s3469-ranking-copies/results.md`.
- **Reopens**: as S1003's: S3570's reading, or memguard ends a runner.

## The runner lets go of more kinds of old line (2027-01-01, S3580)

- **Weighed**: a further attempt after S3569, not enough because a case was left: several kinds of line that no runner asks for once old were not on its
  lists, and the lines kept from before the cut still grew by 4.3 MB a day.
- **Taken**: past the cut, green re-checks go as green runs do, `hand-in-conflict`, `priority` and `memory-refused` go whole, a hold's `builder-ended` and
  `hand-release` go with it, and of `promoted` and `run-places` the last alone stays; `test-again` goes past eight days (`AGAIN_S`), since its writer looks back
  seven. 94.4 MB to 86.7, and about 1.1 MB a day less growth.
- **Rejected**: the old hand-ins, 0.69 MB a day, the largest part left: whether one is superseded or on `main` is asked of them all.
- **Rejected**: old batches, landed lines and runs of no tier: they no longer grow.
- **Measurements**: `measurements/2027-01-01/s3580-kept-growth/results.md`.
- **Reopens**: S3570 reads a runner at more than 100 MB two hours after its start (a GUESS), or a reader asks a line that is gone.

## The live runner read with its four changes in (2027-01-01, S3570)

- **Weighed**: S1003, S3569, S3469 and S3580 were each measured by a probe, and their bar, 100 MB two hours after a start (a GUESS), was left to the live runner.
- **Taken**: the reading: 263 MB of anonymous memory in the middle of 21 looks, and a peak of 541 MB, where it was 690. The bar is missed. The kept logs and a ranking are
  some 153 MB of it by the probes, and about 110 stand unaccounted for: S3583 asks what they are, and S847 has the peaks.
- **Rejected**: waiting for a runner two hours old: it starts again at each new build, 4 to 33 minutes apart that day, and has its memory within ten seconds.
- **Measurements**: `measurements/2027-01-01/s3570-live-runner/results.md`.
- **Reopens**: S3583 or S847 lands, or memguard ends a runner.

## The moves of tasks that ended owing something let go, and the 110 MB looked into (2027-01-01, S3583)

- **Weighed**: S3580 left the lines of tasks whose last end owes something, and hand-ins. S3570 found some 110 MB in the live runner that no probe had accounted for.
- **Taken**: an end that owes something closes its task's old lines where the work was handed in since the task's last start, and restart reviews go with their starts: 89.4 MB of kept rows to 83.3.
  Of the 110 MB, about 10 are live and 27 freed while a sweep works. About 65 lie in parts no probe has run.
- **Rejected**: whether the task is ticked: a hand-in tells it from the logs alone, and covers all but 276 of the 3,262 old lines of such tasks. Letting old hand-ins go: a reader asks for any of them by its task or commit.
- **Measurements**: `measurements/2027-01-01/s3583-what-holds-it/results.md`.
- **Reopens**: S847 reads promotion's step, or a reader asks a line that is gone.

## The processes of one Bash call are bounded together, and its greps with a long count refused (2027-01-02, S1121, `call_bounded`)

- **Weighed**: a further attempt after S3504, not enough because a case was left: it bounds each python and node alone, and leaves out compilers and grep. Eight greps of 411 MB
  and a script's own ten compiler places filled the memory two minutes apart. **The cause**: no limit but the containers' shared one applies to what a call starts.
- **Taken**: the memory sampler sums each call's process tree every ten seconds and ends a call past 2,048 MiB, that call alone, and its agent is told. Beside it
  `SHELL_COMMAND_CHECKED_FIRST`'s `long_repeat`, because a grep fills 250 MB in one to four seconds, where the sum is looked at every ten.
- **Rejected**: S3504's bound on every child: each grep and each compiler was under it. A cgroup for each call: the containers have theirs read-only.
- **Rejected**: the shared places' compilers counted: 501 T24 (`BUILDER_MEMORY_WARNED`) found most trees past 3 GiB to be the checks' own compiles, and would not
  kill them. Nor does this.
- **Measurements**: `measurements/2027-01-02/s1121-call-memory/results.md`.
- **Reopens**: a call ended that was right as it stood, or memguard ending a process while one call held more than the bound.
