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

## Marked mechanical tasks stay on Sonnet, told what such builders leave out (2027-01-02, S2868, `downgrade_after_trial`)

- **Weighed**: a first attempt at this trouble; S2864 made the move ahead of its trial. Ten landed moves built again: 8 wrong, 3 seriously, past both bars. **The
  cause**: nothing told a marked task's builder to look again for what names, watches or reads the thing it moved.
- **Taken**: `MARKED` of `lane_dispatch/src/dispatch/model.rs`, told after the brief. Of three wrong cases run again with it, none left a document on the old place and two
  stopped at a choice that was not theirs; neither of the two serious ones came right. Sonnet stays, as the first builders had the same three serious faults until their plan reviews.
- **Rejected**: back to the session's model: it costs some three times as much and had the same serious faults before its review.
- **Rejected**: ten other cases built: past both bars on twenty whatever they show. The live marked tasks are the others, read by S3007.
- **Rejected**: the plan review dropped for marked tasks: it found all three serious faults. Small ones, and a script's batches, have none, on either model.
- **Measurements**: `measurements/2027-01-02/s2868-ten-built-again/results.md`.
- **Reopens**: S3007's figures: a serious fault that got past the plan review, or a place left behind in 20% of marked tasks told the words.

## `session-desk` stays at low after its mend (2027-01-02, S3779, `downgrade_after_trial`)

- **Weighed**: a further attempt after S2783, not enough because left by plan: one serious fault in twenty, so ten runs after the mend were owed. **The cause**: a run told only
  of a `SESSION:` line in its last reply went on past a refused step.
- **Taken**: low stands. No serious fault in ten runs of nineteen begun since the mend, and runs 02 and 12 told a refused step and ended.
  Run 01 told of a held step 9 minutes late, after its next ask: an edge case, as it was told and told rightly.
- **Rejected**: medium put back: the rule asks it only on a further serious fault, and none was found.
- **Rejected**: ten more runs: the GM asks ten, and the live runs settle a rare fault.
- **Measurements**: `measurements/2027-01-02/s3779-desk-after-mend/results.md`.
- **Reopens**: a serious fault found later in a run of `session-desk` at low.
