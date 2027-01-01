## 2026-07-22: a map's regions cropped and read together (commit 37c83d3ead)

- **Weighed**: looking at a drawn map one crop a turn, or cropping every region first.
- **Taken**: `regions_together` (`why.md`), about 2 turns of imagery for a review of 3 maps and not about 10. It stood in
  `docs/guidance/engine/diagnostics.md`; the sorting of 503 T44 joins it to this decision.
- **Reopens**: a tool that shows several regions of a sheet in one call.

## 2026-07-25: batching held by a guard (commit 8fd5e882c6)

- **Weighed**: the written advice alone, or a guard that refuses.
- **Taken**: `lookups_together` and `run_refused`, at first on 6 quick single calls in a row; `bare_read_counted`'s 2 s and 3 s; no
  escape (`why.md`).
- **Rejected**: the advice alone: five days old, it was followed in none of 139 calls.
- **Rejected**: sorting calls by guesswork: how far apart calls arrive and how long they take tell a batch from a run.
- **Reopens**: a refusal of a lookup that depended on the one before it in over 5 of the last 100 landed tasks (a GUESS).

## 2026-08-08: a rolling window in place of a streak (commits 7308a9b025, 84fb20dabe)

- **Weighed**: a streak any batched or slow turn resets, or a count over the last turns; and whether a background launch counts.
- **Taken**: `run_refused` at 3 of the last 6 turns, and `bare_read_counted` leaving out a background launch (`why.md`).
- **Rejected**: the streak: 15 batched turns scattered through 147 single-call ones each wiped it, and the guard fired twice.
- **Reopens**: a refusal of a session that had batched in the turn before, in over 10 of the last 100 landed tasks (a GUESS).

## 2026-08-10: only a lookup is refused, and the bar backs off (commit 61d60fc39b)

- **Weighed**: refusing any quick single call at the bar, or only one shaped like a lookup; and a fixed bar or one that rises.
- **Taken**: the shapes of `bare_read_counted`, and `bar_rearmed` (`why.md`).
- **Rejected**: refusing every shape: of 52 refusals in 752 turns, 21 fell on heredoc patch scripts and 28 on folded commands, and
  one led the session to pad with an empty turn.
- **Reopens**: a session refused more than once in over 10 of the last 100 landed tasks (a GUESS).

## 2026-08-26: an image is no lookup (commit cf6569dc0c)

- **Weighed**: whether reading an image counts as any other Read does.
- **Taken**: `bare_read_counted` leaves images out (`why.md`).
- **Reopens**: a run of one-image turns found in over 10 of the last 100 landed tasks that looked at a map (a GUESS).

## 2026-08-30: a notice one turn before the refusal (feature 164 FR-006)

- **Weighed**: the refusal alone, or its advice said first on a call that is allowed.
- **Taken**: `notice_first`, the refusal, window and back-off kept (`why.md`).
- **Rejected**: the refusal alone: at 127 firings this was the loudest guard.
- **Reopens**: a refusal following a notice as often as not over the last 100 landed tasks (a GUESS).

## 2026-09-14: the notice speaks on any single call (feature 249 FR-001)

- **Weighed**: the notice keeping the refusal's test of shape, or dropping it.
- **Taken**: `notice_first` on folded and background calls too; the refusal keeps its test (`why.md`).
- **Rejected**: the shared test: a session looking things up by folded commands reached the bar with no notice.
- **Reopens**: the GM ruling the notice too loud.

## 2026-09-19: the line in the reviewers' instructions (feature 255 FR-004)

- **Weighed**: telling a checking agent to send its known lookups in one message, or leaving its instructions as they were.
- **Taken**: `lookups_together` said in seven agent files (`why.md`): about a quarter less weight on a later review round
  (255 `research.md` R3).
- **Reopens**: a recorded finding missed in a run with the line and found in one without it.

## 2026-09-26: the notice on every turn at the bar or near it (commit fa462eb384)

- **Weighed**: the notice at exactly one turn below the bar, or there and at every turn above.
- **Taken**: `notice_first` from one below the bar up (`why.md`).
- **Rejected**: exactly one below: 29 of 42 refusals came 3 turns or more after the last notice.
- **Reopens**: the GM ruling the notice too loud.

## 2026-09-26: a folded command does not fill the window (commit f353e848a5)

- **Weighed**: counting any quick single call, or only a bare read. The GM ruled for the second, his option A; no feature or task
  records the ruling, that commit does.
- **Taken**: `bare_read_counted` leaves a folded, heredoc or test-run command out of the count as well as out of the refusal
  (`why.md`).
- **Rejected**: counting them: a session that folded as asked filled the window and had its next bare read refused.
- **Reopens**: runs of folded lookups that one message could have held, in over 10 of the last 100 landed tasks (a GUESS).

## 2026-12-24: how the decision is measured (519 T53)

- **Weighed**: no measure, as the decision stood, or the guard's own log of notices and refusals.
- **Taken**: the log, read by `make guard-log GUARD=batching`; a refusal judged wrong is read from its session.
- **Reopens**: the log no longer naming the turns a refusal counted.
- **Measurements**:
  - `measurements/results/2026-12-24T03-24-00Z/`: 2026-12-10 to 2026-12-24, 677 notices and 32 refusals; no refusal was read for a misfire.

## 2026-12-24: the guard's faults put to tasks (519 T59, T60, T83, T84, T91)

- **Weighed**: writing the guard's reading as the rule, or keeping the rule as decided and filing the code.
- **Taken**: the text kept and the code to follow. For `bare_read_counted` and `bar_rearmed` the faults are in `why.md`: the words
  looked for outside the command are filed as 519 T59, the turns of other tools the guard never sees as 519 T84; 519 T91, filed by
  the close-out's drift run, repeats 519 T84. `notice_first` is kept on single-call turns, the notice on a batch's first call
  filed as 519 T83. Whether an agent's reads get a window of their own under `window_per_session` is filed as 519 T60.
- **Rejected**: the reading as the rule: no ruling left out a lookup for the length of its output, and it would accept what the
  faults do (`why.md`).
- **Reopens**: what 519 T60 or 519 T83 decides; runs of single Bash greps with multi-line output, read in the transcripts, prove to
  be chains where each output named the next search, so none could have been sent together (519 T59); sessions are seen sending
  single reads they already knew they needed with a lone Edit or WebFetch between each, a serial habit that an aged window would
  leave unrefused (519 T84, T91).

## 2026-12-24: the bar falls by call (519 T53)

- **Weighed**: `bar_rearmed` lowering the bar by 1 for each turn that is no bare read, as the card said before, or for each call.

## 2026-12-24: the coordinating session's turns a wake join this decision (470 T60, 519 T61)

- **Weighed**: an ident of its own for the notice 470 T60 built, or a rule here; and, when it was built, a notice or a refusal, and a
  count read from the transcript or kept by the hook.
- **Taken**: by call, so a batch of three lowers a bar of 6 to 3 where a fall by turn would leave it at 5. No source explains the
  choice; it is a GUESS (`why.md`).
- **Reopens**: a source or a ruling that gives the fall to the turn.
- **Taken**: `wake_turns_noticed` and `wake_count_logged` here (`why.md`): what they ask for is `lookups_together`, at a wake.
- **Taken**: the count read from the transcript, which holds the asked call before the hook runs.
- **Rejected**: an ident of its own: it would state the rule and the reason of this one a second time.
- **Rejected**: a refusal past the bar: a long wake can be right, as for a question from the GM that needs reading, and a refusal
  costs a turn, the thing it counts.
- **Rejected**: a count kept by the hook across calls: it can drift from what happened.
- **Reopens**: a median above 4 turns a task-notification wake over the wakes of the last 100 landed tasks (a GUESS).
- **Measurements**:
  - `measurements/results/2026-12-24T05-30-00Z/`: 1,041 task-notification wakes of 2026-12-17 to 2026-12-24, median 2 turns, 247 past 4.

## 2026-12-27: a builder's turns counted by a target (S2220)

- **Weighed**: S2211's scripts run by hand at each look, or a make target.
- **Taken**: `make builder-turns SINCE=<ISO UTC>`: a fix builder's turns by phase, and the calls our guards refused. `lookups_together` is
  unchanged. The turns it showed to be needless went by `GUARD_EDIT_STATES_REASON.builders_source_at_hand_in` and
  `BUILDER_REPORT_FIXED_FORMAT.written_with_hand_in`.
- **Reopens**: its figures no longer agreeing with the transcripts read by hand.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-27/s2220-builder-turns/results.md`.

## 2026-12-27: the guard's effect on turns and tokens (S2167)

- **Weighed**: what the guard's notice changes in the turns after it, no session without the guard being on record (RN-012).
- **Taken**: `notice_first` and `run_refused` unchanged. After a notice the next turn sends several calls 66% of the time against 48% for like
  turns; over all notices the calls a turn do not rise measurably, and at best 0.3% of turns are saved.
  Answers RN-012 with `notice_first`.
- **Rejected**: a stricter guard: single bare lookups are 3.7% of tool turns.
- **Reopens**: a trial with the notice off for every other builder, the one way to its whole effect, which the transcripts kept cannot give.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-27/s2167-four-measurements/results.md`, section 1.

## 2026-12-28: the notice on a wake's turns is retired (S139)

- **Weighed**: `wake_turns_noticed` kept, its bar of 4 raised, or the notice retired.
- **Taken**: retired, with its setting `WAKE_CALLS_BAR`; `wake_count_logged` stands. The turn after the notice sent several calls 18.6%
  of the time, against 35.7% after any other notice. A task-notification wake takes 2 turns in the median, and 25 of the 325 of 2026-12-26
  to 2026-12-28 ran past 4.
- **Rejected**: a higher bar: nothing shows that the same words work better on a longer wake.
- **Reopens**: a median above 4 turns a task-notification wake over the wakes of the last 100 landed tasks (a GUESS).
- **Measurements**: F494's `measurements/2026-12-25/494-t15-hook-output-cost/results.md`; the wakes by the `coordinator-wake` lines of the
  event log.

## 2026-12-29: each agent has a window of its own (S1294)

- **Weighed**: the window kept under the session id alone, or an agent's id joined to it. This answers what 519 T60 asked, a first attempt.
- **Taken**: `window_per_session` with the agent's id joined. In the agent transcripts kept, 33 of the 34 refusals of an agent counted more
  single lookups than that agent had made in all its turns before; five of them had made no turn at all. The
  last had made two of the three counted in its last six turns.
- **Rejected**: the session id alone: an agent cannot batch lookups that another reader made, so the refusal asks what it cannot do.
- **Rejected**: agents left out of the guard: an agent's own run of single reads costs its round trips as a session's does.
- **Reopens**: a refusal of an agent that counts lookups it did not make.
- **Measurements**:
  - `measurements/results/2026-12-29T16-45-00Z/`: 34 refusals in agent transcripts, 33 of them, 2026-12-23 to 2026-12-25, counting others' lookups.

## 2026-12-29: the notice comes with the call's result (S1306)

- **Weighed**: the notice said at the call, with the rule widened to a turn's first call; with the call's result; or at the next turn's
  first call, when the turn before is known to be single. This answers what 519 T83 asked.
- **Taken**: `notice_first` with the result, on a failed call too (`why.md`). Of the 42 notices kept in transcripts since 2026-12-26, 36
  were on messages of several calls; in 7 of the 36 the noticed call had its result before the next call was written.
- **Rejected**: the rule widened: it would tell a session that has just batched to batch.
- **Rejected**: the next turn's first call: that is the call the notice warns of, so it would come beside the refusal.
- **Reopens**: over half of the notices of a week still falling on messages of several calls (a GUESS).
- **Measurements**:
  - `measurements/results/2026-12-29T22-00-00Z/`: 42 notices, 36 of them on messages of several calls.

## 2026-12-29: the guard sees every tool's turn (S1307)

- **Weighed**: the guard's matcher widened to every tool, or the four lookup tools kept and the rule's text cut to what they show. This
  answers what 519 T84 and T91 filed, a first attempt.
- **Taken**: every tool, `bare_read_counted` and `bar_rearmed` unchanged. The suite had passed on the fault, since `karo-guard --only` gave
  the guard a matcher of every tool; it now keeps the guard's own.
- **Rejected**: the text cut to the code: a session was refused for reads that lay any number of turns of other work behind it.
- **Reopens**: sessions seen sending single reads they already knew they needed with a lone Edit or WebFetch between each.
- **Measurements**:
  - `measurements/results/2026-12-29T21-48-00Z/`: 45 refusals in the transcripts kept, 3 of them resting on turns of other tools unseen, all three of agents.

## 2026-12-30: two joins put where the turns were lost (S3141)

- **Weighed**: a further attempt after S2220 and 255 FR-004, not enough because other: S2220 joined the turns after the hand-in and left those
  before the first edit, and a line of advice joins nothing where the reader lacks what the next lookup needs. **The cause**: the builder's prompt
  held no word of what its task is, and `common.md` told it to list a file's functions first and read them after.
- **Taken**: the runner's prompt says each task's title and description (`handed.rs`), and `builder.md` has the first message look for the code
  with them. None of 104 builders told the task by its id alone looked for the code in the first turn (put right by S3156).
- **Taken**: `git grep -nW` in place of the two steps, with git's Rust driver in `.gitattributes`: 67 turns of 48 builders only read what the search before had found.
- **Rejected**: a command of ours that prints functions: git has one. The title in the block of `make builder-brief`, which is near its 2,000
  characters: a builder briefed by hand reads the title first, as before.
- **Rejected**: a stricter guard, S2167's reason standing.
- **Reopens**: under half of the builders told the title looking for the code in their first turn.
- **Measurements**: `measurements/2026-12-30/s3141-joined-turns/results.md`.

## The gain of the title in the prompt is counted by the first turn, not the second (2026-12-30, S3156, `lookups_together`)

- **Weighed**: a further attempt after S3141, not enough because a plain bug: its `pairs.py` took the answer before for text already seen, so
  no name was ever new. **The cause**: a script's figure was believed with no case of known answer tried on it.
- **Taken**: the line mended: 0 of 106 second turns joinable, not 74 of 95. The trigger of S3141 now reads `first.py`: first turns that look for
  the code, 0 of 104 before the title and 4 of 4 after. The change S3141 made stands on that.
- **Rejected**: the second turn kept as the figure: it uses what the first showed whatever the prompt says, so it could show no miss.
- **Rejected**: S3141's change taken back: its reason was sound, its count was not.
- **Measurements**: `measurements/2026-12-30/s3156-first-turn/results.md`.
- **Reopens**: `pairs.py` and `make ttt` telling different turns of one builder as joinable.

## The calls of a wake are counted, and a long row of them is handed over (2027-01-01, S3623, `wake_count_logged`)

- **Weighed**: a first attempt at this trouble: RN-069's reviewer asked how many calls a routine wake takes and whether the session sends them together, and its mark named no
  rule that says so. **The cause**: the count and the batching rule were filed here, the note under the session's wakes.
- **Taken**: nothing new. Answers RN-069 with `wake_count_logged`; `lookups_together` joins the calls and `COORDINATOR_ONLY_ORCHESTRATES.hunt_handed_over` ends a long row.
  By a count of the transcript a wake took 5.6 calls on 2027-01-01; the note's own reader had 8.6 to 10.1 on 2026-12-02.
- **Rejected**: a limit on the calls of a wake: the notice at a count was taken out by S139, as the session sent calls together less often after it than after other notices.
- **Measurements**: `docs/process/REVIEWER_NOTE_NEVER_LOST/measurements/2027-01-01/s3623-five-notes/results.md`.
- **Reopens**: a day's mean past 8 calls a wake (a GUESS).
