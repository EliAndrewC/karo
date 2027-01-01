## A change of comments is asked too (2026-12-28, S2502)

- **Weighed**: `make builder-checks` told by the test run whether code changed, which it learns only after this ask; or the ask made wherever `CRATE=` is given.
- **Taken**: the second, `conflict_refused` changed. At most 10 of 2,183 runs in three days were of comments alone, and one that conflicts is stopped by its hand-in all the same.
- **Reopens**: a builder whose change was of comments alone, refused here for a conflict its hand-in then resolved unasked.

## The questions asked ahead of a hand-in read each file once, and one out of time says where it went (2027-01-01, S3567, `hand_in_question`)

- **Weighed**: a further attempt after S3518, not enough because of a plain bug: its questions asked the tick's refusal with no read held,
  though the tick holds them, and 23.3 of 100 asks ran out of 10 s. **The cause**: what a caller of the tick's judgment must hold for it to
  be cheap is not held by the judgment itself.
- **Taken**: `foreseen` holds its reads, and a timed-out ask of the questions tells each step's seconds. 11.9 to 17.8 s before and 6.5 to
  8.2 s after, three asks each, at load 31 to 38.
- **Rejected**: a higher limit: it is not to be raised. The tick's question left out of the ask: it is what hand-ins are refused for.
- **Measurements**: `measurements/2027-01-01/S3567-ask-time/results.md`.
- **Reopens**: more than 5 of 100 asks passed over for time.

## The questions asked ahead of a hand-in are answered from one reading of the tree (2027-01-01, S3572, `hand_in_question`)

- **Weighed**: a further attempt after S3567, not enough because a case was left: `held_reads` covered the tick alone, so the ask's other
  questions each ran `git status` of their own and the new files were listed by `ls-files -o` beside them. **The cause**: a reading of
  the tree was shared within one question, never across the ask.
- **Taken**: `read_once` in `foreseen/asks.rs` runs the whole ask held and on one tree reading, the one `make builder-checks` already
  wrote (now handed to `asks_hand`), else one written at the start; new files come from `karo_base::untracked`.
- **Rejected**: the hold alone: `builder_done`'s `status --porcelain -unormal` goes through no held reader. A higher limit: not to be raised.
- **Measurements**: `measurements/2027-01-01/S3572-ask-git/results.md`.
- **Reopens**: more than 5 of 100 asks passed over for time.

## An ask parses the pool's hand-ins once, and cuts the plan's headings by hand (2027-01-01, S3574, `hand_in_question`)

- **Weighed**: a further attempt after S3572, not enough because a case was left: the tree's reading was shared across the ask, what is
  parsed of the pool's log was not. **The cause**: what is parsed of a file is kept by no reader unless the reader asks for it.
- **Taken**: `pool_hand_ins` held a call; `heads` and `built_here` read a line at a time in place of patterns over megabytes. 4,316
  million instructions an ask before, 3,146 million after, the same answer.
- **Rejected**: the kept fold `done_lines` for the hand-ins: it missed a log rewritten at the same length in two tests
  (`a_closing_half_is_asked_of_its_build_half_s_code`, `a_checklist_s_task_may_change_comments_alone`).
- **Rejected**: a higher limit: it is not to be raised.
- **Measurements**: `measurements/2027-01-01/S3574-ask-cpu/results.md`.
- **Reopens**: more than 5 of 100 asks passed over for time.

## An ask cuts each plan text once, and copies no earlier verdicts (2027-01-01, S3588, `hand_in_question`)

- **Weighed**: a further attempt after S3574, not enough because a case was left: the hand-ins were parsed once, the plan's texts were cut
  again by each judge. **The cause**: a judge is handed a text and not what was made of it, so each makes it again.
- **Taken**: `sections_once` and `blocks_once`, found by the text itself; the record at its texts without the entries kept beside it; the
  `Built here` label sought in the whole text; the box's pattern run only on a line that could match. 3,198 million instructions an ask
  before, 2,714 million after, the same answer. It holds 24 MiB more, and the processor seconds show no sure gain.
- **Rejected**: the pool's lines parsed for the nine fields the fold reads: 276 million against 257 for the whole lines.
- **Rejected**: work on the digests: callgrind counts them without the CPU's SHA instructions, some 30 times too dear.
- **Measurements**: `measurements/2027-01-01/S3588-ask-cuts/results.md`.
- **Reopens**: more than 5 of 100 asks passed over for time.

## An ask shares its whole texts and lets go of none at its end (2027-01-01, S3604, `hand_in_question`)

- **Weighed**: a further attempt after S3588, not enough because a case was left: the cuts were shared, the texts under them were copied for each
  reader, and the time the system takes for memory was in no count. **The cause**: a reader of what is held gets a copy of it.
- **Taken**: `plan_done` and `tasks_done` are shared; `Splits` reads the two cuts there are; the record's text is not kept beside what is
  parsed of it; `held_last` leaves what is held to the process's end; the rulings are read once a held call. Own processor seconds 1.68
  before and 1.32 after, page faults 95,600 and 71,800, the same answer.
- **Rejected**: glibc's huge pages: two to four times the system seconds on a machine with its memory in use.
- **Rejected**: the review rounds left out of the record at its texts: `bundle/rounds.rs` and `second::told` read them there.
- **Measurements**: `measurements/2027-01-01/S3604-ask-memory/results.md`.
- **Reopens**: more than 5 of 100 asks passed over for time.

## An ask holds its open plan as one text, and copies no review rounds (2027-01-01, S3629, `hand_in_question`)

- **Weighed**: a further attempt after S3604, not enough because a case was left: the archive's text was shared, the open plan was still made
  twice and copied seven times, each cut kept a copy of its text, and the rounds were copied with the record. **The cause**: a reader of
  what is held gets a copy of it.
- **Taken**: `plan_parts::full_shared` and `once::plan` are the one plan of a held call; `sections::share` keeps the shared text itself for its
  cuts; the record at its texts is without `block_reviews`, whose two readers take the record as written; `with_sections` takes its room at
  once. Counted by its tests, not timed: a build of the old program ran past the minutes a task has for trials.
- **Rejected**: a higher limit: it is not to be raised.
- **Reopens**: more than 5 of 100 asks passed over for time.

## An ask counts the second reads without parsing its record again, and copies of it only what a judge asks (2027-01-01, S3645, `hand_in_question`)

- **Weighed**: a further attempt after S3629, not enough because a case was left: the count of second reads, asked of one task in five, parsed
  the standalone tasks' 16 MB record once more beside the parse the ask holds; and a plain bug: S3629 left the rounds out of the record at its
  texts while `small_blocked` read them there. **The cause**: a reader of what is held gets, or makes, a copy of it, and what a copy leaves out is
  written at the copy and not at its readers.
- **Taken**: `alone::pairs` counts the record it is handed; `kept::AS_WRITTEN` names the fields left to the record as written, now 11 of its
  14 MB; a judgment shares the record's blocks (`Layout::have`, `reviewed_blocks`); `blocked::holds` reads the rounds as written.
  366 of an ask's 3,133 million instructions were that second parse, by the old program's count; the new program is not timed: its build ran
  past the minutes a task has for trials.
- **Rejected**: a higher limit: it is not to be raised.
- **Rejected**: work on the digests, 330 million of the count: callgrind counts them without the CPU's SHA instructions (S3588).
- **Measurements**: `measurements/2027-01-01/S3645-ask-record/results.md`.
- **Reopens**: more than 5 of 100 asks passed over for time.

## An ask cuts only the touched items of a file into tokens, and reads no task files for a trial that is decided (2027-01-01, S3659, `hand_in_question`)

- **Weighed**: a further attempt after S3645, not enough because a case was left: each attempt took the dearest readers of the plan and its record, and the question on
  cited rules, which reads code, was none of them. **The cause**: it made everything ready before it asked what had changed, and a trial's end went on being
  looked for after an answer had ruled it out.
- **Taken**: `cited_rules::altered` sets aside each item that stands on both sides, and cuts each other once; `unanswered` no longer reads every task
  file for the trial, which 37 of 190 answers had decided; an archived host is judged on the record held, in place of one written out and parsed again.
- **Rejected**: `archive::review` taking the parsed record: 79 of 89 crates are built on `karo_records`, and the reader in `inside.rs` does it alone.
- **Rejected**: a higher limit: it is not to be raised.
- **Measurements**: `measurements/2027-01-01/S3659-ask-items/results.md`.
- **Reopens**: more than 5 of 100 asks passed over for time.

## An ask parses of its review record only the fields it reads (2027-01-01, S3669, `hand_in_question`)

- **Weighed**: a further attempt after S3659, not enough because a case was left: the record, 16 MB in one file, was parsed whole by every ask, and 11 of the 14 MB of its fields
  are asked by no judge of a text. **The cause**: an ask makes all of a thing ready and then reads a part of it.
- **Taken**: `status::kept::Cut` finds in one pass where each field stands; `reviewed` parses the judged fields and copies none; `written_of` gives a reader the fields or the
  entry it names. The reading took 390 million instructions and 75 MiB before, 211 million and 33 MiB after, of an ask's 2,450 million. The whole ask is not counted: no build of it is kept yet.
  `make decide`, which reads the whole record too, parses the judged fields twice for it, some 0.05 seconds.
- **Rejected**: the earlier entries kept in a file beside the record: every writer and reader of it would change, and the rounds, 5 MB, would stay.
- **Rejected**: `serde_json`'s `raw_value` feature, and a faster `plan_text::heads` in `karo_os` (89 million, some 0.03 s): each compiles nearly every crate again in every tree.
- **Rejected**: fields found by the indent of the record as it is printed: less to pass over, but a broken field that nobody asks would no longer be seen.
- **Measurements**: `measurements/2027-01-01/S3669-ask-fields/results.md`.
- **Reopens**: more than 5 of 100 asks passed over for time.

## No compile is made after a hand-in's stop where no code was edited since (2027-01-01, S2433, `documents_told`)

- **Weighed**: a further attempt after S2034, not enough because nothing enforced the rule: the hand-in asked no compile after a stop on documents,
  and neither the stop nor `make builder-checks` said so. Of 93 such stops 9 were followed by a compile with no edit of code, 33 in all.
  `ONTO_STAGING=1` after a stop also dropped the greens the work had. **The cause**: what the hand-in would ask was known to the hand-in alone.
- **Taken**: `confirmed::settled`, the hand-in's own question of a resume, asked by `meets-staging.sh settled` before `make builder-checks` compiles, in a
  tree that holds a stop; the stop says that no check is owed; `confirmed::carry` keeps the greens past `ONTO_STAGING=1`. It holds for any stop, one on
  code too once its resolution is green. An exception to S2034's `unbroken` line of none: a stated `LAST_RUN_OK` compiles.
- **Rejected**: the stop's words alone: a builder acts on its own habit of checks, as 8 of the 9 did.
- **Rejected**: `ONTO_STAGING=1` refused after a stop: it is also how a builder leaves the stop, to change its work or find it built already.
- **Rejected**: `make rust-test` stopped too: it is how one test is tried on `staging`'s tip, and none of the 9 made it in place of the checks.
- **Measurements**: `measurements/2027-01-01/S2433-stop-compiles/results.md`.
- **Reopens**: a hand-in that asks for a green after `make builder-checks` compiled nothing, or a promotion red for work whose checks were passed over so.
