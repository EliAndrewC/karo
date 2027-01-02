## A report's tick that its builder's hand-in made counts as taken, and is not run (2027-01-01, S3512, `woken_only_to_act`)

- **Weighed**: a further attempt after S1509, not enough because a plain bug: the runner ran every tick a report named, also one whose box the
  hand-in had closed in a commit not yet landed. **The cause**: the coordinator's tree lacks that commit and its plan review, so `make tick` refused.
- **Taken**: the tasks a hand-in closed are read from the pool's `done` line and its commit's message (`ticked_by_hand_in` in `steps.rs`); a
  task the message leaves open is still ticked by the step.
- **Rejected**: every tick of a handed-in builder counted as taken: a task left open by `Leaves open:` would lose its tick unsaid.
- **Rejected**: telling builders not to ask: 537 T27 and 535 T35 asked it on 2027-01-01 with the hand-in's tick already made.
- **Measurements**: `measurements/2027-01-01/s3512-report-ticks/results.md`.
- **Reopens**: a wake for a refused tick of a handed-in task, or a task left open that no one ticked.

## A finding whose task is full is filed as a new task, and one a task already holds is not filed again (2027-01-01, S2316, `filing_wakes_nobody`)

- **Weighed**: a further attempt after S1828 and S1419, not enough because a plain bug: `open_with` took the first task of a mark whatever its size, and
  a filing kept after it was said to fail was made again. **The cause**: `make task-add` finds the bar only once the note is committed, and the
  runner never asked whether the task held the finding. Seen in S2266 and S2315 on 2026-12-28.
- **Taken**: `fits` measures the file on `staging` before a note, `open_at` takes the newest task of a mark, `holder` drops a finding a task of its mark holds, word for word or by the commit it opens with. A failed test's note (`again.rs`) is measured too.
- **Rejected**: filing anew on the refusal: the note is committed by then, and the last line of the refusal does not say why.
- **Rejected**: retiring a full task's `watch:` line, as done by hand: an edit of a second file for what the newest id already says.
- **Measurements**: `measurements/2027-01-01/s2316-full-task/results.md`.
- **Reopens**: a note refused for the 20,000-byte bar again, or one task file holding a note twice.

## A filing whose commit another writer's moved HEAD refused is laid on the new HEAD, and a task left written is not filed twice (2027-01-01, S2479, `filing_wakes_nobody`)

- **Weighed**: a further attempt after S2316, not enough because a case was left: a task written and not committed is not on `staging`, where
  alone it was looked for. **The cause**: `make task-add` read HEAD once, and a commit made by hand takes no lock. Seen in S2469 on 2026-12-28.
- **Taken**: `own.rs` reads a moved HEAD again, 5 tries, as the ledger's commit does; `Filing::filed_once` makes no second task, nor a second note, of one that stands written, and `Filing::remedy` names the `make file-staged` that files it.
- **Rejected**: the runner filing the written task itself: `make file-staged` with a message also commits what the session has under way in that tree.
- **Measurements**: `measurements/2027-01-01/s2479-moved-head/results.md`.
- **Reopens**: a filing refused because HEAD moved under each of its tries, or two tasks of one finding.

## The standstill alarm is not said while a check begun within its bound is in test with no red (2027-01-01, S3696, `standstill_owned`)

- **Weighed**: a first attempt at this trouble; S2497 and S2555 settled what ends a standstill and how soon a helper is started, not a check in test.
  **The cause**: `found` in `stuck.rs` reads only the time since `develop` last moved, so one long green check is a standstill.
- **Taken**: `in_test` holds the alarm and the wake while the last check begun within 30 minutes of that move runs with no red since, and 5
  minutes (GUESS) after its green end for the move. A hung check is `progress_judged`'s `slow-run`.
- **Rejected**: a longer `DEVELOP_S`: a red standstill would be told later, and a longer check would still raise it.
- **Rejected**: holding over any running check: one begun past the bound would hide a standstill already there.
- **Measurements**: `measurements/2027-01-01/s3696-alarm-in-test/results.md`.
- **Reopens**: a standstill of an hour that a check in test kept from being said.

## A filing made by a program is asked no question, by one test for every program (2027-01-01, S3702, `filing_wakes_nobody`)

- **Weighed**: a further attempt after S3229, not enough because a case was left: it answered `NOT_BEFORE` alone, and `LABELS`, `BENEFIT` and a step's
  `NEEDED` still refused filings (`lane.jsonl`, 2027-01-01). **The cause**: each ask in `task_add` had its own exemption, most for a failed test alone.
- **Taken**: `speed_up::by_program` knows all three programs; a speed filing of theirs with no size is written unknown; the step's `NEEDED` answer is in the accepted form.
- **Rejected**: `LABELS=none` in each filer's answers: it would hide the labels the words do settle, and the next ask would be missed again.
- **Measurements**: `measurements/2027-01-01/s3702-asked-programs/results.md`.
- **Reopens**: a filing of the runner's refused with a question left open.

## A note into a full task named by its id is filed as a task of its own that goes on from it (2027-01-01, S3717, `filing_wakes_nobody`)

- **Weighed**: a further attempt after S2316, not enough because a case was left: it measured the file only for a task found by a mark, and one
  named by its id (`into`) refused its note each hour, quietly. **The cause**: the bar was asked of one of the two ways a task is found.
- **Taken**: `watched.rs` asks `fits` of both. The full named task's note is filed as a task whose header says `full: S<n>`, and `taking` follows
  that line for the next one. A task of its own keeps a first, listed finding first and listed, and a figure's mark makes it the figure's task.
- **Rejected**: dropping the note: a named task put first by the look would lose its place with it.
- **Rejected**: finding the follow-on by the mark: two named tasks share one figure's mark, and one's note would go into the other's.
- **Measurements**: `measurements/2027-01-01/s3717-full-named/results.md`.
- **Reopens**: a note refused for the 20,000-byte bar again.

## News of one event in two helpers' words is joined by the clock time they name (2027-01-01, S3729, `desk_answers_first`)

- **Weighed**: a further attempt after S2441, not enough because the rule was too loose: owed items 1041 and 1042 shared under half their words. **The cause**:
  two helpers at work at once each word one event their own way, and `matter` in `owed_due/news.rs` went by the share of words alone.
- **Taken**: texts that name one clock time are one matter at a third of their words. News on a matter told within the hour is marked for the session, and the very words told are not laid again.
- **Rejected**: a lower share for every text: texts on different matters shared up to 0.43 (`owed_due/news.rs`, 2026-12-28).
- **Rejected**: the helper's line refused till it names what it replaces: the runner reads it after that helper has ended (`watchdog/desk.rs`).
- **Rejected**: news on a matter just told dropped: item 1042 held facts item 1041 did not.
- **Measurements**: `measurements/2027-01-01/s3729-one-event/results.md`.
- **Reopens**: one event standing or told as two items, or two matters joined into one.

## An owed job that only names the desk goes to the helper that does jobs (2027-01-02, S3225, `desk_answers_first`)

- **Weighed**: a further attempt after S1925, not enough because of a plain bug: its test for a judgment took "desk" and a word such as "check" anywhere in an item. **The
  cause**: an owed item is long, and both words stand in it for reasons of their own, in a path, an agent's name or a word on what a helper may do.
- **Measurements**: `measurements/2027-01-02/s3225-jobs-to-the-reader/results.md`: all 6 asks the reader had were jobs, and it did none.
- **Taken**: the desk at most three words after a word of judging in one sentence, or the desk named and then "read it" or "read its". A path or an agent's name is not the desk.
- **Rejected**: a mark set when the item is owed: who writes the item would have to know of the reader, and one forgotten gives a judgment to the desk's own kind.
- **Reopens**: a job given to the reader, or a judgment of the desk that a helper did itself.

## A desk helper's word to a builder at work goes to its session by the name ListAgents gives (2027-01-02, S3824, `desk_answers_first`)

- **Weighed**: a first attempt at this trouble: S1844 wrote the line on the helper's page, and no entry since was about it. **The cause**: the page gave the handoff
  notes, which only the next builder's brief names, and `SendMessage` with no word on the address, so that helpers made one up.
- **Measurements**: `measurements/2027-01-02/s3824-words-to-builders/results.md`: of 17 words sent, 14 were refused, and all 3 that were taken arrived.
- **Taken**: the helper has `ListAgents`, sends to the session's name there, and says a builder was told only where the tool said so. The notes are for the next builder.
- **Taken**: `overload.md` and `slow-run.md`, which said the like, say the same now. S1645 had written that nothing reaches a builder at work, which was not so.
- **Rejected**: the page saying that only a stop and a new brief reach it: a message reached 90 headless builders, and a stop is the session's alone.
- **Rejected**: a command that finds the session by its task: `ListAgents` shows the tree, and the message names its task.
- **Reopens**: a word that a helper reports as given and that no builder read, or a helper that cannot use `ListAgents`.
