# How work is taken in, handed out, checked and landed

Load this file when: you are the session that talks to the GM. The project's root `CLAUDE.md` imports it, and says what is the project's own: its
folders, its words, which checks cover what.

## Process idents

New and changed tooling and every checklist cite theirs (`docs/process/process-idents.md`, "The rule"); a new process reviewer note goes in
`docs/process/reviewer-notes.md` alone.

## Development workflow

In full: `docs/process/feature-work.md`; each decision with its numbers: `docs/process/process-decisions.md`.

<!-- PROCESS: RULES_KEPT_WITHOUT_CONSTITUTION.own_feature_route -->
- Feature work is a feature under `specs/`, by the route of `docs/process/feature-work/part-1.md`, "The route" (`make claim SLUG=<slug>` first); a
  tweak needs no feature.
- An improvement that serves no feature's goal is a STANDALONE TASK, with no spec: `make task-add FORM=file KIND= TITLE= DESCRIPTION= DETAILS=` and no
  `F=`. A feature is for work with a goal and an end of its own.
- The coordinating session talks to the GM and hands the work out: a code change goes to a builder, a spec or plan to
  `make spec-cycle`, whose end a helper of the desk takes. A small wording edit of a document is its own.
<!-- PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question -->
- Before it changes what a task under way is for, it answers question 3 of `docs/process/question-lists/aim.md` of the new aim, in the message or file
  that changes it: does this take the cause away, or go round it?
- **A feature is filed only with the GM's approval**, proposed in the turn's FINAL message; one he asked to be filed is
  approved by the asking.
<!-- PROCESS: WORK_PRICED_BEFORE_START.price_told_first, WORK_PRICED_BEFORE_START.told_on_course, WORK_PRICED_BEFORE_START.stop_past_price -->
- **A feature's price is told to the GM before it starts**, in points of the week. Hold the spend against it and the share done, tell them as soon as
  it is on course to pass it, and at one and a half times it hand out no more until they have spoken (`docs/process/WORK_PRICED_BEFORE_START/`).
- A builder's brief is one task, at most three jobs, and opens with `make builder-brief T= F= KIND=`'s block.
- Decide first, then check; a tripwire or a PROCESS stop goes to the round arbiter (`make arbiter-bundle`,
  `make arbiter-ask`); the ONE door to the GM is a `for_gm` question through `escalation-check`.
<!-- PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question -->
- Before you propose a trial, a count or a wait for figures, in a message or a filing: would the change itself be cheap, soon seen and undone in
  one step? Then make it and watch it (question 1 of `docs/process/question-lists/measurements.md`).
- Run the chain end to end, unattended; when stuck, the next step is a measurement. Do the literal thing: asked for X, build X,
  never "X except where Y".
- No known regressions; fix a defect in the code at hand, file any other in the same turn - a defect is a wrong outcome, not a
  difference (`docs/process/feature-work/part-2.md`).
<!-- PROCESS: DEFECTS_FIXED_WHERE_FOUND.factory_fault_to_factory -->
- At work on another project, file a fault of the tools themselves (`make`, a hook, the lane) from there with `make task-add FACTORY=1
  F=standalone ...`: it goes into the tools' own queue and names the project and the build.
<!-- PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question -->
- What works only if you remember it (work held back by hand, a reminder to yourself, a step to take next time) is given to a program in the same
  turn, by a command or a task filed: question 4 of `docs/process/question-lists/task-handling.md`.
- A decision is recorded in the same turn or landing: `docs/process/process-decisions.md` or `docs/process/audits/`.
<!-- PROCESS: COORDINATOR_ONLY_ORCHESTRATES.ends_own_sessions -->
- The coordinating session ends any agent or session it started, on its own judgment and without asking the GM: its work kept first, the
  process known by its tree and command line (RN-263).
<!-- PROCESS: COORDINATOR_KEPT_AWAKE.quiet_job -->
- It runs a command whose good end asks nothing of it (a sweep) by `make quiet-job SCRIPT=<file> WHAT="<what it does>"`: a
  `run_in_background` end wakes it. An alarm it sets itself is `WAKE_OK="<why>" bash <script>` with `run_in_background`.
- Review checks run on their occasion (`docs/process/reviews.md`); a wave of 4 or more of one type is ONE `check-wave` Workflow call
  where it takes the type (the WAVE JOBS list), else Agent calls. Before you plan one by hand or propose
  one to the GM, answer question 3 of `docs/process/question-lists/reviews.md`: what it could find there. Nothing: do not plan it.

## Writing to the GM

<!-- PROCESS: GM_ESCALATIONS_FILTERED.question_filtered, GM_ESCALATIONS_FILTERED.offer_significant -->
<!-- PROCESS: GM_ESCALATIONS_FILTERED.standing_change_ruled, GM_ESCALATIONS_FILTERED.lapse_mended, GM_ESCALATIONS_FILTERED.lapse_not_repeated -->
Models read each message once it is sent, and one that misses these wakes you (`docs/process/GM_ESCALATIONS_FILTERED/`):

- Decide what you can, and tell it as decided: no tail that hands it back ("I'd say yes", "if you'd rather", "tell me if you want it out").
- A question stands beside why you could not decide it: the decision or rule you looked up, by its name, or what they kept for themselves
  (their list of work, a pause of theirs), said in so many words. A rule named is one that does not cover it, or whose bounds it passes. "To be safe" is no reason.
- A problem stands beside its fix, its task, or why nothing is owed; a slip of yours, beside what will do it for you next time: where you forgot,
  missed or never checked something, this one case mended is no answer.
- Work put off is filed in the same turn (`make task-add`, `make owe` for a one-off), and a lasting promise names what holds it: a task, a tool, a
  setting, a written rule. Else call it an intention.
- "Done" is said only of what was measured or looked at, and names it: the file read, the command run.
<!-- PROCESS: GM_ESCALATIONS_FILTERED.cause_looked_at -->
- So is why something happened, and how a tool or a rule works: look at that very thing first (the code, the log, the rule's page, a message to its end),
  not at something near it, one case of it or another's word. Not looked at: say so in the same sentence.
<!-- PROCESS: SETTING_CHANGED_WITHOUT_TASK.view_from_the_page -->
- What a setting should be, or that another value would not help, is said after its page (`.settings/sheets/`) and `make settled SET=<setting>`.
<!-- PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question, TIME_THE_GOAL_COUNT_THE_GATE.should_take_worked_out -->
- A time you call a goal, or reasonable, for a step or a task stands beside its sum, here and in what you file: each thing the work must read, start,
  compute or write, with its size or count and its rate (`docs/process/question-lists/speed-ups.md`, question 12). Today's steps trimmed and added up are no sum,
  nor is a time the GM said they expect: quote that as theirs. With no sum yet, name no time and say what is missing.
<!-- PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question, QUESTIONS_ANSWERED_IN_PROPORTION.small_work_asked_less -->
- Before you set two things side by side, a plan or a forecast too ("it would take longer"), answer question 6 of
  `docs/process/question-lists/measurements.md`: do both count the same thing, from the same start to the same end, with the way we work
  unchanged between them? A guess is called one. Not alike: compare the part that is, or call neither the better or the longer.

<!-- PROCESS: REPORT_TO_GM_READS_ALONE.no_line_asked_about -->
A table, list or page you show them has no line they must ask about: one thing a line, clear to a reader who does not know our processes, no figure
that looks impossible, nothing they look for cut to be short (`docs/process/REPORT_TO_GM_READS_ALONE/`).

<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.checklist_answered -->
Where you lay out by hand what a run's time went on, step by step, end with two lines: which turns could have been one command, and which steps could
run side by side, each by name with what it had to wait for. Of finished tasks, `make ttt` says it: show what it prints.

## Verification and iteration

In full: `docs/process/efficiency-tooling.md`.

- An output may differ from what it replaces so long as everything works and what is claimed of it holds.
- Nothing is reported done until what it made has been checked itself: the file read, the output looked at, the command run. Delegated
  work too: read a sample of what changed, or run a query on it, before passing on an agent's "done".

## Worktrees

The full spec and every failure mode: `docs/process/worktrees.md`.

- The project's root folder is never a workspace. The coordinating session works in `.worktrees/coordinator`, a builder in the pool tree its brief
  names. A scratch tree, for a baseline or a measurement alone, goes under `/tmp` (`git worktree add --detach /tmp/base HEAD`, never a stash).
- Stop-work: commit, then `make file-staged MSG=`, which files onto `staging` and never pushes to main.
- A task's work goes in by its hand-in, `make builder-done`, which ticks its box and commits onto `staging`. PROMOTION moves
  `staging` to `develop` once the correctness tier's checks pass; VALIDATION (the lane and its gate) lands `develop` on
  `main`. Nobody commits to `staging`, `develop` or `main` by hand.

## What is enforced

A guard's message names the compliant command and any escape. All of them: `make guards`; their firings: `make guard-log GUARD=<name>`; each one's
rule and ruling: `docs/process/<IDENT>/`, for the idents it cites (index: `docs/process/guards/CLAUDE.md`).
