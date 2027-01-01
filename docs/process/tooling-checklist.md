# The tooling checklist (2026-12-26)
<!-- PROCESS: TASK_APPROACH_ANSWERED.checklist_by_domain -->

Load this file when: starting a task tagged `[kind: <kind>/tooling]`, whose plan section answers part A, and whose file carries the
questions on a process change.

**Tooling** here is our whole software factory: the process and its rules, and the tools, hooks, checks, lane, builders and reviews that
carry it out. Work on the maps themselves, on the engine that draws them or on the research behind them is the map project's, and answers a
checklist there. `make task-add` refuses a task whose `KIND=<kind>/<domain>` names no domain. A fix made by hand, with no plan section, answers [hand-edit-checklist.md](hand-edit-checklist.md).

The [question lists](question-lists/CLAUDE.md) of the task's own types ask the rest. Nothing here is asked again after a failure: tooling
work owes no part B. The habits of a task at work are in [work-habits.md](work-habits.md).

## A. At task start (the Approach block)
<!-- PROCESS: TASK_APPROACH_ANSWERED.answered_before_tick -->

Answer each in the task's plan section, under its number. One line is enough where one line is true. The numbers are those of the same
questions in the map project's checklist.

1. **The goal, in the world.** What will be so when this is done, and for whom?
3. **Where each comes from - checked, not remembered.** List each rule, threshold and limit the work is held to, and its source: **G**, a
   ruling of the GM's, quoted and dated; **R**, a page of the research record; **O**, ours: a measurement, or a convenience. Find it before
   answering. An **O** is a knob to move, never a target to defend. What only came of how the code was written is **O** too, and no reason
   is thought up for it. **Ask it of the task's own line**: a remedy or a figure there that the GM's words do not hold is **O**. Say what else
   was weighed, or take a better one. A figure in a task's title, the GM's guess too, is kept as his words and
   is never the aim: what the work should take is worked out. A figure with no source or measurement is called a guess, and is not what shows the work done.
   <!-- PROCESS: TASK_APPROACH_ANSWERED.line_remedy_weighed -->
   **Where the work picks a limit or a size that others must pick too** (how long a page, a function or a file may be), say also what they
   do: the entry of an earlier look, or one search of the web, with its date. No more than one.
   <!-- PROCESS: DECISION_RECORDED_WHERE_MADE.outside_practice_dated -->
9. **Done, measured.** What shows it done: the test that is red now, or the figure, beside what it is today. One goal: a second one found
   on the way is a task of its own.
12. **Before any fix.** What is actually wrong: the finding, the check or the tool this puts right? If nothing, it is not a defect
   (`docs/process/feature-work/part-2.md`): a claim the code does not literally match, where the behavior is fine, is mended by restating
   the claim.
   <!-- PROCESS: DEFECT_IS_WRONG_OUTCOME.effect_named -->

# The questions on a process change
<!-- PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.block_asked -->

`make task-add` writes the first six into every tooling task's file, and the other two where its rule is one it adds or changes. `make
plan-section T=<task> LISTS=1` prints what settles each. `make decide` refuses a task that names a rule and leaves one open. The field `rule: none: <why>` answers the first and ends them. `rule-check` looks for the rule and the earlier attempts by itself, before it
reads the answers, and blocks a rule that does not fit, an attempt left out or a false "no rule"
(`docs/process/PROCESS_CHANGE_NAMES_ITS_RULE/criteria.md`).

A **process change** is any change to how our process behaves or what it asks: a rule, hook, check, tool, lane step, checklist or reviewer,
a new setting, or what a setting does. A new value for a setting is none, nor is a file split, nor a bug that bears on no rule.

The questions are answered before the work is built, as [answering.md](question-lists/answering.md) says. Where a type's list asks the same
thing, one answer serves both: write it once and name it in the other (`as question 3 of the Hook list`).

| # | The question | Any work | A rule added or changed |
|---|---|---|---|
| 1 | Which rule does this serve, change or add? | yes | yes |
| 2 | Is this a further attempt at something tried before? | yes | yes |
| 3 | Why was each earlier attempt not enough, and what in this work mends that? | yes | yes |
| 4 | Which three figures will show how it went? | yes | yes |
| 5 | Could the first figure look good while what was complained of goes on? | yes | yes |
| 6 | Which of the figures, if missed, would mean damage that goes on? | yes | yes |
| 7 | How many past cases would it have caught? | no | yes |
| 8 | Do the GM's words here settle a case this task does not touch? | no | yes |

## 1. Which rule does this serve, change or add?

- **SETTLED BY**: the `rule` field of the task's file, written `serves`, `changes` or `adds` with `<IDENT>.<rule>`, and the rule's line on
  its card, read now. A bug that broke what a rule says serves that rule, though no rule changes. Work that is no process change answers
  "no rule: " with a clause saying why, and leaves the others.
- **DEEPER WHEN**: no rule on a card fits, or two do. Then work `docs/process/placement-checklist.md`, and name an existing decision for a new rule
  before a new decision. Where the work serves several, name each, the one its figures judge first.

## 2. Is this a further attempt at something tried before?

- **SETTLED BY**: the entries that `make plan-section` prints as tried before at the rule, read before the approach is chosen, and each
  that tried to mend the same trouble named by its task or date. None is an answer, with the command that showed it. A fix made by hand has no
  task to print them for: `make rule-history RULE=<IDENT>.<rule>`.
- The same trouble means that what is complained of now is what the earlier work set out to mend, whatever its means. A trouble that the earlier
  work brought with it, or left aside and said so, is a new one: a first attempt, with that entry named beside it, even where its `Reopens`
  line foresaw it.
- Work that puts back what an earlier entry took out, or takes out what one put in, is always a further attempt at that entry's trouble, whatever
  it is wanted for now: that trouble comes back with it.
- **DEEPER WHEN**: an entry on the same trouble has had its `Reopens` case come true, which makes this a further attempt; or someone has
  complained of this trouble before and the list shows no attempt. Then search the histories (`docs/process/*/history*`) in the words of the complaint. An attempt still being built,
  or landed less than an hour ago, is named with why this work does not wait for it.

## 3. Why was each earlier attempt not enough, and what in this work mends that?

- **SETTLED BY**: for the latest attempt, and each earlier one whose reason differs, one reason in these words, with what shows it, and what this work
  brings against it, here in brackets: a case was left (every case listed, below); a plain bug (the test that would have caught it); the rule was too loose (the rule reworded on its card);
  nothing enforced the rule (a tool, or else a question or a reviewer's criterion); the wrong checklist was used (what let it be picked, mended);
  a question was missing (the question, on its list); a reviewer did not see it (the criterion or the bundle that would have shown it); or
  `other: ` with your own. A first attempt says so. A step of a job that was cut into steps beforehand says `left by plan`, and is no repeat.
  <!-- PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.every_case_counted -->
- A further attempt also counts every case of the trouble, found by a search and not from memory: ``every case: 12 found by `<the search>`, 9 mended, 3
  filed as S7``, the last two adding up to the first, or `no case left: <why>`. `make decide` refuses it without.
- After two attempts or more, also **the cause under them all**, in one sentence opening "The cause:": what gives rise to the trouble, never how
  it shows. Say whether this work takes that cause away or leaves it standing. Work that changes only how it shows leaves it standing, and then
  the cause is mended first, here or in an open task named.
- **DEEPER WHEN**: the history does not say why it fell short. Then write "not recorded" and what the code or the logs show. Only an open task
  that mends the whole reason, and was open before this work and not filed by it, may stand in place of mending it here: name it.

### What mends each reason

| why it was not enough | what the same work brings |
|---|---|
| a case was left | every case of it, listed by a search and each mended or filed |
| a plain bug | the test that would have caught it, and no more |
| the rule was too loose | the rule reworded on its card, so that the case is plainly inside it |
| nothing enforced the rule | something that does: a tool first, a checklist question or a reviewer's criterion where no tool can |
| the wrong checklist was used | what let it be picked, mended |
| a question was missing | the question, added to the list that should have asked it |
| a reviewer did not see it | the criterion or the bundle that would have shown it |

The entry the work writes in the rule's `history.md` says it in fixed words, so that a tool can count them. Its `Weighed` bullet opens:
"a further attempt after <tasks>, not enough because <reason>". An earlier task found to have been one that did not say so is named there as
well: "<task> was a further attempt after <tasks>" (`make process-changes` counts both).

## 4. Which three figures will show how it went?
<!-- PROCESS: DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at -->

- **SETTLED BY**: one figure that shows it works, one that shows it broke nothing else, and a count that shows it was used at all. Each with the
  command that prints it, its value today, and the line it must stay on the right side of.
- **DEEPER WHEN**: no command prints it. Then save a script that prints it in the decision's `measurements/` and name it by `make look-script`: a figure within its
  line by a command costs no agent. Only where no script could count it is it left to an agent (`by_hand`), which reads it once, a day after the landing. It counts what is so on the day of the look, never what one saved reading says; a script with dates written in it is named with
  "its dates moved".
  A figure a person reads says how its cases are drawn and each is judged; over records that carry only a date it starts the day after the landing.
  Its reader builds nothing, starts no agent and runs no suite: name the log, record or saved script that holds the cases, tried once, and not
  a line that a command prints to its caller alone.
- A change of wording, a message or a document alone names no figure: its trigger says `minor` and why, and it gets no look.
- The change writes the three once, in its own commit, as the `looks` trigger whose form `make plan-section` prints without `LISTS=1`; an audit
  entry it owes points to them.
- The first figure counts what this change can move, and little else: of a total with several causes, the part that is its own (`make screen-turns`
  prints one by cause). Else the change is called a failure for what others do, or a success for it.
- A stage that is fed by another is judged for each change it carries, never by its length alone: more changes in one promotion make it
  longer and are no fault. Put the whole way beside it, from a task's start to `develop`, and the tasks landed an hour.
- A figure left to a person names the log or record that holds its cases already. Its reader runs nothing that writes, so one that names a suite to
  run stays unread. Where it can be read only at certain times, such as with builders at work, it says so.
- Work that mends a miss found in a sample that takes no more cases takes that figure's trigger out, where its own three ask the same of what it
  mended: a later look could only read the old cases again.

## 5. Could the first figure look good while what was complained of goes on?

- **SETTLED BY**: the trouble in the words it was complained of, and one way it could go on with the figure unmoved. If there is one, take another
  figure, or count beside it what it cannot see.
- **DEEPER WHEN**: the work itself changes what the figure counts, leaves something out of it, or allows some form of the trouble. Then try that
  form: does the figure show it?

## 6. Which of the figures, if missed, would mean damage that goes on?

- **SETTLED BY**: for each of the three, "ongoing damage", with what would be lost each hour, or "a minor miss". The figure named is marked
  `"ongoing": true` in the `looks` trigger that holds it, or the hand-in is refused: the mark settles how soon a miss is worked on. Where none is, the answer
  opens with "None".
- **DEEPER WHEN**: work could be lost or stopped with no figure of the three showing it. Then the figure that shows it broke nothing else is the
  wrong one: take one that would.

## 7. How many past cases would it have caught?
<!-- PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.past_cases_counted -->

Asked where the `rule` field adds a rule or changes one, never of work that only serves one.

- **SETTLED BY**: past cases of the fault, by a command or a list named: how many this change would have caught, and how many sound ones it would
  have stopped. A program counts over as many as it likes. Where an agent has to read each, start with about 5 of the fault and 2 sound ones in one
  call, and go on, to 20 at most, only where the answer is still unclear and would change what is built. Written so: `caught 14 of 20, stopped 1 of
  30`, and what lists them.
- **DEEPER WHEN**: it catches under half, or stops more than one sound case in ten (GUESS): change it and count again before it is built. No past
  case stands on record: say `none on record: <where you looked>`, and stop.
- The caught share goes into the change's `looks` trigger as `"past_cases": "caught 14 of 20, stopped 1 of 30"`, or its hand-in is refused: each look
  is read against it.

## 8. Do the GM's words here settle a case this task does not touch?
<!-- PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.preference_becomes_rule -->

Asked where the task's file quotes the GM; its answer is passed over elsewhere. Read their words in the task's notes too.

- **SETTLED BY**: a case outside this task, named, that their words would settle, or none found. Where there is one, they state a preference: it is a
  short named rule, with their words in the decision's `why.md`, placed by steps 2 to 4 of [placement-checklist.md](placement-checklist.md) and written
  in this change. Answer `rule: <IDENT>.<rule>, same rule` or `weighed together` or `own decision`, with why. Where there is none, answer
  `detail: "<their words>"` and why they bear on this task alone.
- **DEEPER WHEN**: some of their words are general and some a detail. Then the general ones make the rule, short, and the rest stays in the task's file.

# The worked example: S1509
<!-- PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.example_shown_twice -->

On 2026-12-25 the GM wrote "I'm still seeing some chattiness in the terminal also". S1509 was built that day. It had the runner take
some steps that used to wake the session, and told the session to end a turn that had nothing to say with no text, "or a lone `.` where the
harness needs some". The GM was then shown a message of one period: "I hope that the solution to our chattiness is not one-character
messages, because that is just the worst of both worlds". The questions did not exist yet. The first column is what its plan section did
say on each point.

| # | What it answered at first | What it should have answered |
|---|---|---|
| 1 | Four rules changed or added, in no order; `COORDINATOR_KEPT_AWAKE.woken_only_to_act` among them. | changes `COORDINATOR_KEPT_AWAKE.woken_only_to_act`, first, since a wake that asks nothing is the trouble; then `GM_ESCALATIONS_FILTERED.unasked_turn_quiet`. |
| 2 | After S153. | A further attempt. `make rule-history` shows 468 T129, 477 T486 and 477 T546 (2026-12-03 to 12-15), an entry of 2026-12-24 in no task, and 526 T20, 524 T13 and S153, all three of 2026-12-25. |
| 3 | S153's line "leaves it to the session to be silent"; so its words were changed to say how such a turn ends. | 468 T129 to 526 T20: the rule was too loose, holding for one kind of line after another. 524 T13: nothing enforced the rule, since it only counts turns. S153: the rule was too loose. The cause under them all is **the needless wake**: of the 585 builders' ends its search read, 32 at most named a step the runner could take, and S1532 then found a command's end behind 144 of that day's 371 turns. Mend that first; how a turn ends matters less when it is not opened. |
| 4 | Lines a turn the GM did not start, by `make session-turns`, fewer in the week after than in the week before (1.6 to 2.2). Nothing on what it might break, or on use. | Works: turns the GM did not start and that had nothing to tell, by what woke them. Broke nothing: an ask the session never heard of, wanted none, read from the lane's log. Used: steps the runner took at a builder's end. |
| 5 | Not asked. A text with no letter or digit was left out of the count. | Yes. The lone `.` is a message to the GM, and the count passes over it: **the figure cannot see its own failure**. Count each turn that ends with nothing to tell, with no text, a lone mark or a stock line. And try the belief it rests on: does the harness need text at all? |
| 6 | Not asked. | An ask that was lost is ongoing damage. The others are minor. |

What followed: S1532, the same day, took the period out, counted the turns it had hidden, and had a hook keep a filing's end from waking the
session. It was not enough either: S1588 came after it. The tries stand in the histories of `COORDINATOR_KEPT_AWAKE` and `GM_ESCALATIONS_FILTERED`.

A second example, answered before it was built, is in S1530's file (`specs/closed/standalone-tasks/S1530.md`, "The questions feature 529 has
asked of every process change"): a question to the GM that was named once and then forgotten.
