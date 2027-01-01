## A handover before a restart (2026-12-03, 470 T59)

- **Weighed**: the coordinating session's context past 400,000 tokens, read again on every call: compaction in place, against a file of its
  state written at a set size and a fresh session started from it.
- **Rejected**: compaction alone: its summary rewrites the GM's words and the lane's state (`docs/process/audits/coordinator-handover.md`,
  "Weighed"; 470 T59's line gives the cost of the long context alone).
- **Taken**: the command, with `states_from_targets` and `gm_words_carried`; and a Stop held past a set context, 200,000 tokens, until a
  handover was written.
- **Measurements**: a trial file of 2026-12-02 was 361 lines and 34 KB, about 9,000 tokens, every section under `SECTION_LINES`.
- **Reopens**: the cost of a closed task no lower with the restart than before it, the measure 470 T59 set; or a session past the set context
  that the hold does not stop.

## The restart retired, the file kept (2026-12-09, 477 T269)

- **Weighed**: the hold had gone silent after a session's first handover: 17 compactions past 200,000 tokens drew none. Ask again after
  each compaction, or retire the hold and the file's hand-off to a fresh session.
- **Rejected**: asking again: each would ask for a restart that does not come, the GM having chosen compaction over it on 2026-12-03
  (`specs/503-top-level-tidy/rulings-2026-12-03.md`, "Autocompact chosen over the restart (2026-12-03)").
- **Taken**: `handover_by_hand` and `stop_noted`: the hold, its escape, its setting and the hand-off are gone; the command stays, one of
  the two handovers written until then having been run by hand (`docs/process/COORDINATOR_HANDOVER_NOTE/measurements/2026-12-09/477-t01-handover-cost/results.md`).
- **Reopens**: no handover run by hand over the last 4,000 landed tasks (a GUESS: about 30 days of them, 3,824 task ids in the subjects of
  `develop`'s commits from 2026-11-25 to 2026-12-25; the handover log names no task, so the window is read as those tasks' span), the
  command and the note then retired too; or a session that read one after a compaction and still asked the GM again, or missed a builder or
  a repair the file held.

## An ident of its own (2026-12-25, 528 T16)

- **Weighed**: which decision owns the command and its note, until now recorded in an audit entry alone (finding 01.6 of
  `specs/528-undocumented-process-decisions/findings/ONE_AGENT_PER_JOB.jsonl`; the reasons below are 528 T16's plan section's and the
  rejected idents' cards'): `COORDINATOR_KEPT_AWAKE`,
  `POOL_TREES_KEPT_BUSY`, `COORDINATOR_ONLY_ORCHESTRATES`, `ONE_AGENT_PER_JOB`, or an ident of their own.
- **Rejected**: `COORDINATOR_KEPT_AWAKE`: it holds a Stop so that something wakes the session; this holds none and wakes nobody.
- **Rejected**: `POOL_TREES_KEPT_BUSY`: it shares the guard's file alone, and its card named the note as no rule of its own.
- **Rejected**: `COORDINATOR_ONLY_ORCHESTRATES`: it says what the session may do itself, not what outlives its context.
- **Rejected**: `ONE_AGENT_PER_JOB`, written with this one from the same findings: it refuses a second agent, and nothing here is refused.
- **Taken**: this ident, each rule as the code has it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-08-00Z/` - 2 handovers written, the last on 2026-12-04; 85 compactions of the two
    coordinating sessions since 2026-12-12 and no handover beside them; the note current.
- **Reopens**: a state or the GM's words lost to a compaction that the file would have held.

## The main session's window is lowered by its own start, never by a shared setting (2026-12-31, S3238, `handover_by_hand`)

- **Weighed**: a first attempt at a window for the main session alone: the GM asked whether 100,000 tokens would do. **The cause**: the
  window is kept by model, so one value holds for the main session and every builder.
- **Taken**: 250,000 tokens and a smaller start, both in one file given to `--settings` as the session starts. Proposed to Host, who
  starts it; no rule here changes.
- **Rejected**: the environment variable: a headless builder started from the session inherits it (tried).
- **Rejected**: `--autocompact`: the documentation does not list it among the flags a session keeps in the background.
- **Rejected**: 100,000 tokens: the start alone is about that size after a summary.
- **Measurements**: `measurements/2026-12-31/s3238-main-window/results.md`.
- **Reopens**: a builder started with the Agent tool summarized before its cap; or a week's cost no lower than at 400,000.

## The main session's summary is told what to keep, by a section of the root CLAUDE.md (2026-12-31, S3249, `handover_by_hand`)

- **Weighed**: a further attempt after S3238, not enough because it did not do its point 4, the summary's instructions. **The cause**: the
  summary was told nothing, and directions of the GM's stood in the newest summary alone.
- **Taken**: `# Compact instructions` in the root `CLAUDE.md`, which builders do not load; the older directions written to
  `docs/instructions/gm-standing.md`.
- **Rejected**: a PreCompact hook: its output reaches the summary too, but it would have to tell the main session from a builder, which the
  root `CLAUDE.md` does with no code. Words after `/compact`: only a summary run by hand takes them.
- **Reopens**: the next own summaries losing a direction of the GM's, or still carrying finished work and command output.

## The summary names the file that holds a direction, and the session's start lists only what it dispatches (2026-12-31, S3396, `handover_by_hand`)

- **Weighed**: a further attempt after S3249, not enough because the rule was too loose: seven summaries of 2026-12-31 were still 28,000 to 31,600
  characters, with the GM's messages of earlier days and directions a file holds. **The cause**: the summary was told what to keep and not what a file
  already holds, and each start lists every agent type and tool there is.
- **Taken**: `# Compact instructions` says what goes by name, what `gm-standing.md` holds and what is kept word for word; the directions in no file
  written there; 11 agent types a program alone starts, `AskUserQuestion` and the skill `claude-api` turned off in the session's settings file; shorter
  agent descriptions; `main-session.md` without what a hook says when it matters.
- **Rejected**: denying `CronCreate`: two guards send a session to it. Limits named by their file alone: the file is not read at each start.
- **Measurements**: `measurements/2026-12-31/s3396-first-turn/results.md`.
- **Reopens**: a summary that lost a limit or a direction in force; or the first turn no smaller over the next three summaries.

## The session's context is kept small by its window, with no restart past a size (2027-01-01, S3623, `handover_by_hand`)

- **Weighed**: a further attempt after 477 T269 and S3238, not enough because other: both settled the matter, and neither said that it answers the GM's note on what the
  session costs. **The cause**: the note's mark named the rules on wakes alone.
- **Taken**: nothing new. The note's reviewer asked whether the session is "handed over before it bloats": the GM chose the summary over a restart on
  2026-12-03, and the window was lowered on 2026-12-31. The mean context at a call was 430,000 to 590,000 tokens on 2026-12-02 and 147,262 on 2027-01-01.
  Answers RN-069 with `handover_by_hand`.
- **Rejected**: a daily count of the context in `make session-turns`: it prints the tokens read for each closed task, which a larger context raises.
- **Measurements**: `docs/process/REVIEWER_NOTE_NEVER_LOST/measurements/2027-01-01/s3623-five-notes/results.md`.
- **Reopens**: a day's mean context past 250,000 tokens again (a GUESS).
