## Low effort read at 78 finished tasks (2026-12-28, S2560, `judged_by_sheet`)

- **Weighed**: low kept, back to by turns, or medium for a kind of work. At the same sizes a task costs 23.7% less than before (15.2% to 30.6%), and of the
  15 tasks in trouble each was read: one red of broken behavior, caught in time, and one bug of a task's own, never seen to happen.
- **Taken**: low stays, and no kind of work is given medium: none has enough tasks on low to say so.
- **Rejected**: the default of `builder-effort` set to low now: bugs found after a day are not in yet. S2723 sets it.
- **Reopens**: a severe fault of a low task's own making, or S2723's look.
- **Measurements**: `measurements/2026-12-28/s2560-low-first-look/results.md`.

## Every check judged by the GM's bars, its words mended before its tier (2026-12-28, S2610, `downgrade_after_trial`)

- **Weighed**: a further attempt after S2582, not enough because the rule was too loose: it asked for the known faults and gave no share that may be
  missed, so both checks were failed on every finding in every run; and after S2609, not enough because the rule was too loose: it put the
  bars for the plan review alone.
- **Weighed**: `builder-step-check` back on Opus, against staying. S2625 put its questions anew, and Sonnet gave Opus's verdict on 15 steps, six
  runs each. The page it had been failed on, `light.md`, both models now refuse, for its row counts no fault.
- **Taken**: the bars for every check, and the order: read what was missed, mend the words once, run the same cases again, then the dearer
  tier. The GM: "another option is to ask ourselves whether a better checklist or set of instructions could have helped Sonnet".
- **Taken**: `note-mark-check` stays on Sonnet at high effort: one item of seven missed in 3 of 4 runs, 3 of 28 verdicts, which stops nothing.
  Two Opus runs disagreed on two items of ten.
- **Rejected**: its instructions mended now: it is inside the bars, and new words would owe a trial of their own.
- **Reopens**: a serious fault that `note-mark-check` let by, or its edge misses past 20% on more than the one bundle tried.
- **Measurements**: `measurements/2026-12-28/sonnet-5-6/results.md`, whose verdicts of the two are by the older rule.

## The first agent below medium: `measure-reader` at low (2026-12-29, S2644, `downgrade_after_trial`)

- **Weighed**: a first attempt for an agent; builders had gone to low before it (S2548, S2560). The GM: "I never tested out going below medium, and this
  seems like a good time to at least see what that results in".
- **Taken**: low, on 60 figures it had settled at medium, read again at both efforts. It costs 23% less (10% to 34%), missed one serious case in 36, as
  medium did, and one edge case in 60.
- **Rejected**: its words mended now: it is inside the bars, and new words would owe a trial of their own.
- **Rejected**: the kept verdict as the answer key. Worked by hand, 3 of the 40 kept as a miss or a damage had been neither, and a fourth is none by the page as it is now.
- **Reopens**: a miss or a damage it read as good, found later on more than one figure in twenty of those looked at.
- **Measurements**: `measurements/2026-12-28/s2644-low-measure-reader/results.md`.

## `session-desk` at low, ahead of its reading (2026-12-29, S2778, `downgrade_after_trial`)

- **Weighed**: a further step after S2644, which left the other agents to this task: replay first, as there, against the move first.
- **Taken**: the move first. The desk files, holds and closes things in the live lane, so no case can be run again. S2782 reads 100 live runs at low against
  94 at medium.
- **Rejected**: the other agents in the same change: one at a time, so that a fault has one cause. They are S2783's.
- **Reopens**: S2782's figures: over 5% serious faults or 20% edge cases, or a run that costs no less.
- **Measurements**: `measurements/2026-12-29/s2778-low-session-desk/results.md`.

## Tasks marked mechanical, on Sonnet ahead of their trial (2026-12-29, S2864, the GM)

- **Weighed**: a first attempt for this work, after S2591 and S2596, which moved other kinds. Left to the small changes' trial, a move or a rename is
  on Sonnet only where its kind is `local` and its rule is served, and then by turns.
- **Taken**: `session_tier_named` with a third exception, told by a mark in the task's own file and not by its words. A marked task is in
  neither arm of the small changes' trial. The GM: "that kind of renaming things or moving things around could be a Sonnet task".
- **Rejected**: telling such a task by its title: "move" and "rename" open work that decides where a line is cut too.
- **Rejected**: a setting of its own: `builder-model` ends it, and a mark taken off ends it for one task.
- **Reopens**: S2868's figures: of ten built again on Sonnet, one or more wrong after its brief was mended, or a finished task that costs no less.

## A builder that mends a red at the setting too (2026-12-29, S2879, `session_tier_named`, the GM)

- **Weighed**: a further attempt after S2548, not enough because other: it, and the move of 2026-12-28 after it, left the menders at the user's own
  effort, so that a mend at low would not hide what the trial cost. That trial has ended (S2560). The GM: "have we measured anything that
  indicates that medium is better than low". Nothing has.
- **Taken**: `builder-effort` holds for a repair on the run list, a batch's fix-up and the correctness tier's repair, and the line of the last two keeps
  the effort they started at. By turns, the last two have no task and so no arm.
- **Rejected**: a setting of its own for the menders: no figure asks for another value.
- **Reopens**: menders at low that leave the same red standing more often than those before 2026-12-29.

## Several agents in one call (2026-12-29, S2875, `set_by_command`)

- **Weighed**: a first attempt: 43 agents were set one by one on 2026-12-29, a commit and a filing each.
- **Taken**: `A=` takes several names, which share the model, effort and reason, in one commit. All or none, each refusal said, so that
  no call leaves a list half set.
- **Rejected**: an agent already on the tier passed over in silence: a set that changes nothing is refused for one, and so for each.
- **Reopens**: agents set one by one again for one reason.

## A set tried on the tests that read it (2026-12-29, S2887, `set_by_command`)

- **Weighed**: a further attempt after S2880, not enough because other: it mended the one test that a set, 29ba251a5a, had turned red in a promotion,
  and any other test that reads these files could be the next. S2635 and S2875 had left a set with one scan, held to be all that reads them.
- **Taken**: the programs of the correctness tier's tree, since the coordinator's tree builds none. The set's files are laid over that
  tree's in a mount namespace of the run's own, because a test reads the tree its program was built in.
- **Taken**: a red counts only for a test that is green without the set, since that tree may stand at another commit or move meanwhile.
- **Rejected**: building the crates anew: it takes minutes, and a set was made to compile nothing.
- **Rejected**: a set refused where no program stands: it would wait for a promotion again.
- **Reopens**: a test red on `develop` or in a promotion for a set, or a set refused for a red not its own.

## Builders that mend failing tests, on Sonnet ahead of their trial (2026-12-29, S2860, the GM)

- **Weighed**: every builder of a red on the session's model, as S2591, S2596 and S2864 left it, against Sonnet where the red is in tests alone. The GM
  asked for it at low effort.
- **Taken**: `session_tier_named` with a fourth exception, by a setting of its own, `test-mends-model`, for the first builder alone. The builder is told to
  give back a red that shows broken behavior, since no output tells one for certain.
- **Taken**: low effort, `test-mends-effort`. It answered as medium did on the five past reds that both settled, three of broken behavior among them; both failed the largest.
- **Rejected**: S2864's reasons against a setting of its own and against telling a task by its title. This work must end without ending `builder-model`'s trial, and a
  title that says tests fail names the whole of the work, where "move" does not.
- **Reopens**: S2876's figures: a test that asks less than before, broken behavior mended as a test, or a price no lower.
- **Measurements**: `measurements/2026-12-29/s2860-test-mends/results.md`; the week's spend on such builders is 0.5% of all.

## Small changes to tooling, all on Sonnet (2026-12-29, S2606, `session_tier_named`)

- **Weighed**: a first reading of S2596's trial, 37 finished tasks on Sonnet against 26: all of them on Sonnet, none, or more tasks first.
- **Taken**: all of them, `small-on-sonnet`. The typical price is 51.8% lower (28.7% to 67.2%) and lower at like sizes; the minutes are not shown longer. Reds are 3
  against 0, which chance gives one time in five; none of the six bugs that name a Sonnet task is its own.
- **Rejected**: 40 an arm first. The price was plain, and 40 would not settle reds.
- **Rejected**: Sonnet at medium again for two reds in its first four tasks at low: too few, and low is the GM's word of that day.
- **Reopens**: S2951's figures: bugs of the tasks' own, or reds at low effort still far past medium's 1 in 33.
- **Measurements**: `measurements/2026-12-29/s2606-small-on-sonnet/results.md`.

## `session-desk` at low, the first ten runs read (2026-12-30, S2782, `downgrade_after_trial`)

- **Weighed**: a further step after S2778, which moved it ahead of its reading: medium put back at once, low kept for good, or ten more runs of each read.
- **Taken**: ten more, S3050, with low left as it is. No serious fault in ten runs of either; edge cases 2 at low, which is at the 20% bar and not under it, and 1 at medium.
- **Rejected**: medium put back on the price. Low is no cheaper (54 k in the middle at both, mean 72 k against 66 k), but the scatter is too wide to call it dearer.
- **Rejected**: the words mended here. S2990 has just mended them for one of the two edge cases.
- **Reopens**: S3050's figures: a serious fault, or edge cases in 20% or more of the twenty.
- **Measurements**: `measurements/2026-12-30/s2782-session-desk-read/results.md`.

## `session-desk` at low, settled on twenty runs (2026-12-30, S3050, `downgrade_after_trial`)

- **Weighed**: a further step after S2782, whose ten runs of each effort left low's edge cases at the bar itself: low kept, or medium put back.
- **Taken**: low kept. Of twenty runs of each, no serious fault at either; edge cases 3 at low (15%, the bar 20%) and 2 at medium.
- **Rejected**: medium put back on the price. The middle is 54 k at both, and `make how-sure` could not tell them apart (S2782).
- **Rejected**: the words mended here. All 3 edge cases at low are a line sent up that need not have gone, and S2990 has narrowed that line since: none of the first 14 reports after it woke the session.
- **Reopens**: a serious fault at a look, or more than 18 of a hundred runs that wake the session.
- **Measurements**: `measurements/2026-12-30/s3050-session-desk-second-ten/results.md`.

## A session of its own is told its row's effort (2026-12-30, S3057, `session_tier_named`)

- **Weighed**: a further attempt after S2782 and S3050, not enough because a plain bug: no launch named an effort, so their runs at low ran at
  medium. `--effort` at each of the lane's launch commands, against one point where the program is started. Claude Code takes an agent file's
  `model:` for `claude -p --agent` and passes over its `effort:`, so 241 of 244 such runs at a row of low ran at medium.
- **Taken**: `karo_lane_facts::row_effort`, asked where the lane starts an agent and by `model_trial`, reading the row; a row on `session` asks none.
  The watchdog says a session's run whose replies show another effort than its row (`effort-off`). `session-desk`'s row is `tried: no` again.
- **Rejected**: each command builder passing its own: the next launch written would be missed, as these were.
- **Reopens**: a run of an agent in a session of its own at another effort than its row's.
- **Measurements**: `measurements/2026-12-30/s3057-own-sessions-effort/results.md`.

## The plan review stays on Sonnet, its words mended once (2026-12-30, S2645, `downgrade_after_trial`)

- **Weighed**: a further attempt after S2609, not enough because a question was missing: its page had the reader open what an answer names, and
  never test what a decision says is so. **The cause**: a decision restated passes for one tested.
- **Taken**: Sonnet kept. Of ten pairs it let by 1 of Opus's 3 serious faults and 16 of its 24 edge cases, both past the bars; but Opus let by 14
  of Sonnet's 21, and a second Opus run let by the same serious fault and 9 of 11 edge cases.
- **Taken**: two steps added to `plan-review`. On the cases they were written from, a real serious fault is named with its harm in 9 of 9 runs, 5
  of 9 before; a run costs 81 k, 56 k before and 146 k on Opus. That it now meets the bars is not shown: the cases are too few.
- **Rejected**: back to Opus, at nearly twice the price, since it agrees with itself no better.
- **Rejected**: a second mend, for the harm now put on the one sound case in 3 of 3 runs, 0 of 3 before: it costs a second look and stops
  nothing, and one case is too few to mend by.
- **Reopens**: the looks of S2645: more than half of first reads with a harm, or a serious fault let by in over 5% of sections.
- **Measurements**: `measurements/2026-12-30/s2645-plan-review/results.md`.

## The look at the ten pairs ends, all read and their miss mended (2026-12-30, S3209, `downgrade_after_trial`)

- **Weighed**: S2609's figures read ten pairs and no more. Look 2 read them all, and S2645 mended what it found.
- **Taken**: the trigger is taken out: S2645's asks the same of the mended page, over every section it judges.
- **Rejected**: ten more pairs on Opus: S2645 found that a second Opus run lets by as much as Sonnet does.
- **Reopens**: a miss at a look of S2645.

## An agent linked from the tools is held by their table alone (2026-12-31, S3284, `tier_pinned`)

- **Weighed**: a first attempt at this trouble: no entry here is of a second project. **The cause**: the scan took each file of `.claude/agents` for
  the project's own, and `/diagram` links 30 from the running build, whose tier the tools' own scan has held equal to their row.
- **Taken**: a file that resolves into the tools' directory owes no row, and a row for one is refused as a copy. A launch, and the
  watchdog's look at one, take the effort from the linked file, as no row says it. `make agent-model` refuses to set one: it would have
  written through the link into the running build.
- **Rejected**: judging it by the tools' table: the running build holds none, and the tools' scan has judged it already.
- **Rejected**: passing over every linked file: one linked from elsewhere is held by no scan, and still owes its row.
- **Measurements**: `measurements/2026-12-31/s3284-linked-agents/results.md`.
- **Reopens**: a linked agent running at another effort than its file says.

## A repair of lint findings or untested lines alone starts on Sonnet at low effort (2026-12-31, S3325, `downgrade_after_trial`)

- **Weighed**: a further attempt after S2860, not enough because left by plan: it took only a red in named tests, so a red of lint or coverage alone stayed on
  the session's model (`builder-model`). **The cause**: `mends::repair` passed over a batch's fix-up, where those reds go.
- **Taken**: the same settings, `test-mends-model` and `test-mends-effort`, for a repair whose units are lint or untested files alone, at the
  GM's word (2026-12-31) ahead of a trial; S2876 reads them with the tests'. The first builder alone, told when to give it back.
- **Rejected**: a setting of its own: the GM asks the same of both, and `session` already ends it.
- **Rejected**: taking a crate's red `cover-run` line: it is a failed run, a test failing under coverage, not an untested line.
- **Reopens**: a finding silenced or a test asking less to pass, or a finished repair that costs no less, its second builder counted.

## A replay gets the section as it was hashed, the change's specs/ files and today's settings (2027-01-01, S3466, `downgrade_after_trial`)

- **Weighed**: a further attempt after S2614, not enough because a case was left: it took the section from the frozen bundle, which lacks a task's answers on a process change, and left out all of
  `specs/` and the settings. 105 of 111 replays had their verdict refused. **The cause**: the copy held another text than the one whose hash its bundle asks for, and today's tools read a tree older than their settings.
- **Taken**: the section by its hash from `plan-seen/`, where every judged text is kept; the change's `specs/` files, less the judged task's own, rulings, and new tasks its section does not name;
  the settings files the copy lacks, lent outside its diff. Where the copy's section still hashes otherwise, its bundle asks for that hash.
- **Rejected**: the new hash alone, with the cut section left: the verdict would be recorded, on a text the first review did not have.
- **Rejected**: the section from the commit that closed the task: it is written after the review and can name what the review found (S2614).
- **Rejected**: the tools built at the case's own commit: a compile for each case, and a trial is of today's check.
- **Measurements**: `measurements/2027-01-01/s3466-replay-setup/results.md`.
- **Reopens**: a replay refused, or a finding of one that is false, for what its copy holds or lacks.

## Twelve agents stay at low effort, their live runs read, and the desk's words mended once (2027-01-01, S2783, `downgrade_after_trial`)

- **Weighed**: a further attempt after S2782 and S3050, not enough because of a plain bug: the runs they read as `session-desk` at low ran at medium (S3057), and the other agents were
  not read at all. **The cause**: a run's effort was taken from its agent's file and not from its own replies.
- **Taken**: low stands for eleven agents, ten runs of each at low holding no serious fault. `session-desk` has one in twenty: a step it was to do now was refused and it told
  nobody. Its page now has such a step told at once, and S3779 reads ten runs after that. Their rows say `live`. The fourteen with fewer runs are S3773's.
- **Rejected**: `session-desk` back to medium now: the rule mends the words once first, and they left this open. None in forty at medium does not show that medium would have told it.
- **Rejected**: a second ten of the other eleven: the GM asks it only of an agent with a serious fault, and ten more would still not show a share under 5%.
- **Rejected**: a trial or a replay: the GM's words of 2026-12-30, "without having to do the measurements in advance".
- **Measurements**: `measurements/2027-01-01/s2783-low-live-runs/results.md`.
- **Reopens**: a serious fault found later in a run of one of the twelve that ran at low; of `session-desk`, in the ten that S3779 reads.
