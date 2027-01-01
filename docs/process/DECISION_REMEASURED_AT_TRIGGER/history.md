## A look is a command with its line, and an agent starts only past it (2026-12-30, S3199, `process_change_looked_at`)

- **Weighed**: a further attempt after S2042, not enough because other: it gave every figure with no command to an agent at each look, and 713 of
  the 869 triggers that stood had no command at all. Those agents took 81.9 M tokens a day over three days. **The cause**: the form showed
  builders a figure in words, and no command could run a script saved beside a decision.
- **Taken**: the form shows two commands, and `make look-script` runs a saved script. A figure past its line is checked by one agent before a task
  is filed. One with no command is read once, a minor change never, and one nobody could read files no task.
- **Rejected**: the looks dropped. 30 of 163 figures judged by a command were missed at some look, and 176 of 1,182 read by an agent.
- **Rejected**: the day's question dropped with them: one agent a day, 1.1 to 2.4 M tokens, under a rule of its own.
- **Measurements**: `measurements/2026-12-30/s3199-look-tokens/results.md`.
- **Reopens**: `make look-script` over that folder's `tokens.py` above 30 M tokens a day, or below 10 misses.

## A look counts what is so when it is taken (2026-12-28, S2440, `process_change_looked_at`)

- **Weighed**: a first attempt at this trouble. S2042 had an agent read the figures left to a person; six of them could only give an old number,
  whoever read them. F503.T75's counted the findings of one saved reading, so its first look filed S2426 for faults S2193 had put right.
- **Taken**: `process_change_looked_at` says that a figure counts what is so at the look, and question 4 of `docs/process/tooling-checklist.md`
  asks it of whoever writes one. The six are mended: F503.T75's and S2193's count the guides as they stand; S2215's, S2033's, S2045's and
  S1808's name scripts with fixed dates, and now say to move them.
- **Rejected**: more of the 1,144 figures left to a person mended. Left as they are: those whose script is given its times, or reads all there is; S1309's, which
  says to move its date; S2048's, whose `results.md` is named for its method (its second look counted 0, the file 6); 503 T71's, which holds
  the folder as it stands against a sorted list. S2211's and S2208's scripts begin at a fixed day and have no end: they show a new
  fault, among the days before the change too.
- **Rejected**: a check that refuses a figure naming a saved file: most that name one name a list or a method, and a wrong refusal stops a hand-in.
- **Rejected**: the scripts changed to take their dates: each is the record of how its own results were got.
- **Reopens**: a miss filed over what an old file says, or a seventh such figure.

## A window in a figure's words begins at the landing (2026-12-28, S2559, `process_change_looked_at`)

- **Weighed**: a first attempt at a trouble S2042 brought: its page had the agent count from the landing "unless the figure's words say
  otherwise", and "over the last 7 days" was read as saying so. S2440 named two scripts that show the days before too, and left them. Of the
  72 misses an agent had read by then, 7 counted cases from before; three had none since: S1916, S1808 and S2452.
- **Taken**: the page and the card say that such a time never reaches back past the landing, and that a count with too little of it gone is
  `early` or `nothing`. Read again by that on 2026-12-28 at 22:10Z: S1916 0 (of 17 builders ended at the cap, 15 were briefed at the same
  sweep, S2286 and S2465 were held on purpose), S1808 0 (one candidate, S2312, whose check ended green), S2203 4, S2222 2, and 5
  more refusals since its look whose free memory was not read. The last two are misses still.
- **Rejected**: a check that refuses such words in a trigger: 74 of the 1,564 figures left to a person say "the last N days", the words are
  sound once they begin at the landing, and a refusal stops a hand-in and leaves those that stand.
- **Rejected**: the records of those looks written again: each says in `how` what was counted, and the tasks filed from them are open.
- **Reopens**: a miss filed whose cases all came before the landing, or a figure put off as `early` that was past its line already.

## A miss that a later change mended is not filed again (2026-12-29, S2976, `process_change_looked_at`)

- **Weighed**: a further attempt after S2650, not enough because the rule was too loose: it left out the cases of an old build alone. Look 2 at S2233
  counted 17 from 2026-12-28T03:00:42Z and filed S2773, though S2543 had mended the same rule at 22:18:28Z: 17 of 372 builders before it, 0 of 229
  after. S2426 and S2427 were filed so too, and each withdrawn as already built.
  **The cause**: a look counts from its own change's landing and asks nothing of what landed on the rule since.
- **Taken**: the agent's page lists the later changes to the rule, each with its landing and title, and says to count a miss from the last one that
  set out to mend that trouble. A command's miss is run again from the landing of the last one whose own `works` is the same figure.
- **Rejected**: every figure counted from the last change to its rule: 83 of the 193 misses on record had a later one, up to twelve, and most
  mended something else. The look ended by the later change: its two other figures are still its own.
- **Rejected**: a command's miss let off where the figures differ or it takes no `{start}`: nothing there tells a mend from another change.
- **Reopens**: a miss filed whose cases all came before a later change that mended them, under another rule too, which this does not reach.

## A figure over review records is read from the day after the landing, with the draw written out (2026-12-30, S2729, `process_change_looked_at`)

- **Weighed**: a first attempt at this trouble: looks 1 and 2 at S2633 left its figure `unbroken` as `unread`, since a record in
  `karo-plan-reviews` carries only a date and the words did not say how 20 are drawn or what each is held against. **The cause**: the
  figure named what to count and not how to reach it.
- **Taken**: the words of that figure in `PLAN_REVIEWED_BEFORE_TICK/ident.json` name the script's call, the positions drawn and the three
  things counted; "turned out to matter" is read as a later task or repair over the same point. Read so: 1 of 20, no miss.
  Question 4 of `tooling-checklist.md` asks the same of the next such figure.
- **Rejected**: a saved script that draws the 20: the reading of each is still a reader's, and `no_command` stands.
- **Measurements**: `measurements/2026-12-30/s2729-unbroken/results.md`.
- **Reopens**: look 3 at S2633 leaving `unbroken` as `unread`.

## The look at what stands seeks things that hide a fault, too (2026-12-30, S2762, `standing_things_looked_at`)

- **Weighed**: a first attempt at rows 21 and 74 of `make question-misses`: turns hidden from the GM, and a lint fixer whose breakage a later step
  undid, both built before question 3 of the Aim list was written, and never asked it. **The cause**: none of the look's seven kinds was this one.
- **Taken**: an eighth kind, sought first among the limits, waits and retries of `.settings/knobs.json`, where S2166's first list began.
- **Rejected**: a look of its own: the same reader goes over the same settings on the same day.
- **Reopens**: a look whose eighth list holds nothing worth filing.

## Three unread figures are read where a log already held the answer, and their words now name it (2026-12-30, S3127, `process_change_looked_at`)

- **Weighed**: a further attempt after S2042, not enough because other: it gave such figures to an agent that may run nothing that writes, and these
  named a suite to run, a join with no place to make it, or an hour with builders at work. S2402 told that reader where a figure's words are
  defined, which was not what was missing here. **The cause**: the figure named what to count and not where a reader finds it already recorded.
- **Taken**: the words of the three name the source: the event log's suite lines (S2936), two reviewers under one text digest (S2789), the
  runner's own `stat`, and `nothing` where no builder is at work (S850). Question 4 of `tooling-checklist.md` asks the same of the next figure.
  Read so: 0, 0 and 83.6 s in 100 s, the last a miss that S2998 holds.
- **Rejected**: the reader let run the suites: it is read-only, and promotion had run both some 40 times since the change.
- **Rejected**: a new task for S850's miss: S2998 is open for the same processor time and now has the reading.
- **Measurements**: `measurements/2026-12-30/s3127-three-unread/results.md`.
- **Reopens**: one of the three left as `unread` at look 3.

## A figure's words name a place its reader can open (2026-12-31, S2756, `process_change_looked_at`)

- **Weighed**: a further attempt after S2729 and S3127, not enough because the rule was too narrow: they named the source for four figures and said
  how cases over dated records are drawn, and the card still did not say what the reader may not do. 21 figures of looks 1 and 2 were `unread`: 7 were too wide to finish,
  6 asked for a build, a test suite or an agent, which the reader may not start, 2 for a hand-in's reply, which no log keeps, 2 for a script
  the guard refused, and 4 for some other reason.
  **The cause**: whoever wrote the words was never asked to try them as a reader who only reads.
- **Taken**: `process_change_looked_at` and question 4 of the checklist say so. 19 of the figures were read by hand and 14 of them worded again (S2633's and S850's keep the words those two tasks gave them, with
  the runner's command and the place of a closed task added), with
  six others of `UNFINISHED_CARRY_LANDS_NOTHING` that asked for the same replies: the event log's `carry` rows name each such hand-in's
  commits and files, and `entries.py` holds what landed against them. Two changes whose figures can count nothing now lost their triggers.
- **Rejected**: the reader let build or start agents: it runs beside the builders eight changes at a time, unwatched.
- **Rejected**: a check at the hand-in that refuses such words: whether a log holds a case is not told from the words.
- **Measurements**: `measurements/2026-12-31/s2756-unread-figures/results.md`.
- **Reopens**: a figure written after this that is `unread` for a case no log holds, or for a build, a suite or an agent.

## The look at finished tasks reads the load only over the spans in which steps ran (2026-12-30, S3010, `time_judged_with_load`)

- **Weighed**: a further attempt after S2292, not enough because the load was set over every hour of a span, the idle ones too. **The cause**:
  `machine_load::over` was handed a whole window, so a quiet night lowered the mean beside the times of a busy evening (the look of
  2026-12-30T02:24Z: stall 18.3% while builders ran, 0.7% after).
- **Taken**: `pace/busy.rs` hands it the spans of the look's tasks' steps and promotion's, and for the side before those of any pool tree
  and of promotion in the day before, the look's own tasks apart; the page says how many hours each is.
- **Rejected**: the samples that show a stall above some floor: a floor is a guess, and the build lines say when steps ran.
- **Rejected**: the same change in every other caller of `machine_load::over` in this task: each picks its spans from other records, filed apart.
- **Reopens**: a look whose load is again moved by hours in which nothing it judges ran.

## A trigger whose sample is full goes with the change that mends its miss (2026-12-30, S3209, `process_change_looked_at`)

- **Weighed**: a further attempt after S2976, not enough because the rule was too loose: it leaves the cases before a mend out of a later look, and
  said nothing of a sample that can get no case after it. S2609's figures read the pairs of `second_plan_reads`, which stop at ten. All ten were
  read at look 2, which filed S2992, and S2645 mended the page. Look 3 could count them again, or find nothing to count and be filed as unread.
  **The cause**: nothing asked the change that mends a miss what is left for the old trigger to read.
- **Taken**: S2609's trigger is taken out of `CHECK_AGENT_PINS_ITS_TIER`. S2645's asks its three questions of every section judged since the mend:
  faults let by, blocks, verdicts given. The card and question 4 of `tooling-checklist.md` ask the same of the next such mend.
- **Rejected**: the trigger kept for its third look: no pair can be added, so it can say nothing of the mended page.
- **Rejected**: a check that refuses such a trigger: that a sample is full stands in the code that draws it. Of the 869 triggers standing on
  2026-12-30, searched for figures over pairs, a first so many or a fixed time, no other had its miss mended by a later change.
- **Reopens**: a miss filed by a look on cases that an earlier look had read and a landed change had mended.

## Every reader of the load takes it only over the hours in which steps ran (2026-12-30, S3210, `time_judged_with_load`)

- **Weighed**: a further attempt after S3010, not enough because it mended `make pace` alone. **The cause**: each caller handed
  `machine_load::over` a whole window, idle hours included.
- **Taken**: `over` narrows its spans itself to the steps of the event logs (`machine_load/ran.rs`), so no caller has to; where no log
  tells of a step the whole spans are read. Over one day the processor stall was 4.9% in all hours and 15.1% in the 5.5 h steps ran.
- **Rejected**: each caller picking its own spans, as S3010 did in `pace/busy.rs`: five callers and the watchdog, and the next one forgets.
- **Rejected**: a stall floor on the samples: a floor is a guess (S3010).
- **Reopens**: a load again moved by hours in which nothing it judges ran.

## The follow-ups filed before a miss was checked are sorted once (2026-12-31, S3241, `process_change_looked_at`)

- **Weighed**: a further attempt after S3199, not enough because other: it has a miss checked before it is filed, and 167 follow-ups filed before
  that stood open with nobody having asked. **The cause**: a miss was filed as it was read; S3199 took that away for new ones.
- **Taken**: each was put through S3199's four questions by one reader, from its text, its later looks, the commits since and the commands run
  again. 71 are closed, 32 joined to a task that stays, 64 kept with the loss and the severity noted in each: 1 critical, 4 major, 58 minor, 1 theoretical.
- **Rejected**: a small true fault closed as not worth its tokens: that is the GM's to say.
- **Rejected**: an agent for each, or four over all: most were settled by a command or a commit that served many at once.
- **Measurements**: `measurements/2026-12-31/s3241-follow-ups/results.md`.
- **Reopens**: a task closed here filed again by a look for the same figure, or a kept one that its builder finds to be no fault, more than one in ten (GUESS).

## A true miss becomes a task only where it is worth one (2026-12-31, S3341, `process_change_looked_at`)

- **Weighed**: a further attempt after S3199, not enough because a question was missing: its four ask whether a miss is true, and none whether it
  is worth its mend. S3241 then kept 64 true ones, and 27 of them were held as not worth building. **The cause**: whatever was found true was
  filed, and what it costs was asked only afterwards, by hand.
- **Taken**: the same agent answers four things more in the same reply, and a miss let go is `small`, kept in the record and asked anew at the
  next look; a figure in words has a third look for that. The tool puts a line found too strict right in the trigger. An answer left out files the
  task. The three times, 2.20 dollars and 8 minutes are GUESSES.
- **Rejected**: a second agent for the four: the first has the cases open already.
- **Rejected**: the closing of the held follow-ups on this replay: its reader had seen how they were sorted. A blind one is owed first.
- **Measurements**: `measurements/2026-12-31/s3341-worth-replay/results.md`: 26 of 27 held ones let go, 23 of 32 listed ones kept, not blind.
- **Reopens**: a blind replay that lets go more than 9 of the 32, or a `small` miss that a later look finds to have been worth a task.

## The four worth-a-task questions stay as they are after a blind reading (2026-12-31, S3342, `process_change_looked_at`)

- **Weighed**: a further attempt after S3341, not enough because other: its replay was not blind. Its **Reopens** came true: a blind reading let
  go 21 of the 32 listed ones, above 9. The 32 were listed in one quick pass, so each of the 21 was looked at again as it stands: 17 are
  mended, not seen of late, or cost less than their mend, and 4 (S2661, S2572, S2608, S2500) cost more.
- **Taken**: no change to the questions, 4 of 65 being under 1 in 10. By the answers 48 follow-ups are closed and 6 freed for building.
- **Rejected**: the questions reworded so that the 21 are kept: it would fit them to a list that was no answer key.
- **Rejected**: a cost nobody measured answered as "not known". Three of the four misses are of that kind, too few to change a question for.
- **Measurements**: `measurements/2026-12-31/s3342-blind-replay/results.md`.
- **Reopens**: a `small` miss that a later look finds to have been worth a task, above 2 (`LATER` of `s3341-worth-replay/closed.py`).

## The look at standing things is the end of the notes it was made from (2026-12-31, S3370, `standing_things_looked_at`)

- **Weighed**: a further attempt after S2166, not enough because a case was left: its eight notes still stood as unfinished. **The cause**: the look was made and the notes' marks were not set.
- **Taken**: no rule changes. Answers RN-025 with `standing_things_looked_at`. Answers RN-027 with `standing_things_looked_at`. Answers RN-054 with `standing_things_looked_at`.
  Answers RN-136 with `standing_things_looked_at`. Answers RN-160 with `standing_things_looked_at`. Answers RN-222 with `standing_things_looked_at`. Answers RN-241 with `standing_things_looked_at`.
  Answers RN-242 with `standing_things_looked_at`. S3427 adds the hooks, reviews and duties.
- **Reopens**: the look due 2027-01-27 is not made.

## The look at what stands takes in the hooks, the reviews and the duties (2026-12-31, S3427, `standing_things_looked_at`)

- **Weighed**: a further attempt after S2166, not enough because a case was left: its lists held no hook, review or duty asked what comes of it for what it costs.
  **The cause**: our question lists are asked of new work alone.
- **Taken**: a ninth kind, in `standing_things_looked_at`. The first time, the whole list of hooks and reviews was read and the three
  worst hooks were filed: the README guard to become one check at the commit and the hand-in (S3446), the refusal of the session's ninth command in a row
  (`COORDINATOR_ONLY_ORCHESTRATES.hunt_handed_over`) to come out (S3444), and the look after a script to be left out in builders' trees (S3447). Each needs Rust, and
  this was built in a tree that compiles none. No note of the process reviewer's is answered by it: those the task names are in S3445.
- **Rejected**: a look of its own for hooks and reviews: the same reader goes over the same settings on the same day.
- **Rejected**: setting `coordinator-by-hand` to 0 now: the GM asked for that rule to be held by a tool, so its end is weighed and told them, not switched.
- **Measurements**: `measurements/2026-12-31/s3427-standing/results.md`.
- **Reopens**: none of the three worst landed by the look due 2027-01-27; or a hook found by hand to cost more than it gives that `hooks.py` had shown.
