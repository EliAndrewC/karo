# `docs/process/question-lists/` - the questions worth asking of each type of work

Look here when you answer, attach, check or write a question list. The GM signed the lists off on 2026-12-22 (495 T43). The pages
marked "as signed" were moved here from `F495/question-lists/`, only their opening lines changed since, to say so. `make task-add`
reads the list of each type and writes its questions into a new task (S1089, S1090, S1528): keep the form of its table
and questions.
A list written since then (`speed-ups.md`) says so at its head.

<!-- PROCESS: REVIEWER_NOTE_NEVER_LOST.pointer_names_the_note -->
On a question's **From** line, `RN-<number>` says where the question came from, and `Answers RN-<number>.` that it answers that note. Write the second
only where it does.

<!-- PROCESS: DECISION_REMEASURED_AT_TRIGGER.standing_things_looked_at -->
These lists are asked of new work. What stood before them is looked at every 30 days, by that rule, which asks question 3 of `aim.md` of it
and lists, among others, every limit on how much runs at once and each time one was tightened, structural choices never held against the usual practice, numbers still fixed in the code, and faults left in a report with no task.

`make question-misses` prints what the GM had to correct himself and the serious bugs that got past our checks, with the question of these lists
that should have caught each: read a question's rows before you reword it. The daily helper does so by itself, and adds a question that only
reminds (`GM_ESCALATIONS_FILTERED.correction_names_question`).

- `answering.md` - the four rules for whoever answers a list, and what counts as an answer.
- `aim.md` - the four questions every task is asked first, whatever its types: is the complaint right, is the thing counted right, does the
  change hide the fault, what is it for and what would its limits hide. Written from the GM's words (S1783, S3097); they have not read the page.
- `hooks.md` - the ten questions for a new, changed or standing hook, and which of them a small change answers.
- `measurements.md` - the eleven questions for a measurement or a measuring tool, and which a quick count, a message to the GM or a trial only proposed answers.
- `measurements-tried.md` - that list tried on paper on past cases, what it missed, and what the GM settled: when you change one of its questions.
- `task-handling.md` - the eleven questions for work on how tasks are filed, kept, ranked and given to a builder, by the kind of change;
  written after the sign-off (S1095), so the GM has not read it yet.
- `task-handling-tried.md` - that list tried on paper on seven past cases, and what it missed: when you change one of its questions.
- `lane.md` - the eleven questions for the lane, and which of them a new, a changed, a mended or a standing part of it answers. Written on
  2026-12-25 (S1094), after the sign-off: the GM has not gone through it.
- `checks.md` - the twelve questions for a new, changed or standing check and for a test, and which a small change answers (not yet seen by the GM).
- `moves.md` - the eight questions for a thing moved, renamed, split or deleted, and which of them each kind of move answers. Written
  2026-12-25 (S1096), after the sign-off, and not yet read by the GM.
- `rule-text.md` - the nine questions for a page someone will act on, by whether it is new, changed, put right or standing. Not yet gone through by the GM.
- `reviews.md` - the ten questions for work on the agents that judge: a new review, what one is told, when it is owed, or a standing one.
  Written on 2026-12-25 (S1099), after the sign-off: the GM has not read it. It is not 495's `review.md`, named below.
- `speed-ups.md` - the eleven questions for work that only makes something faster or cheaper, and two more where that work is on the maps;
  its question 13 is asked of any report of where a run's time went;
  they took the place of the performance checklist's seven.
- `speed-ups-tried.md` - that list tried on paper on five past cases, and what it missed: when you change one of its questions.
- `token-efficiency.md` - the seven questions for work that lets a session or an agent spend fewer tokens: whose they are, whether it need be
  read, the same reads counted before and after, what is lost, and whether the launches find their opening in the cache. Written on 2026-12-25 (S1816); the GM has not read it yet.
- `slow-run.md` - the six questions for the session when `make watchdog` flags a slow run; no task carries it. Written on 2026-12-25 (S1639),
  after the sign-off: the GM has not gone through it.
- `promotion-red.md` - the four questions a mend of a red promotion answers before it is called one, by `make promotion-mend`; no task carries it.
  Written on 2026-12-28 (S2497), after the sign-off: the GM has not gone through it.
- `out-of-work.md` - the four questions for the session when nothing is at work and nothing can start: is each goal of the GM's reached, and what
  frees the rest; no task carries it. Written on 2026-12-31 (S3310): the GM has not gone through it.
- `overload.md` - the seven questions for whoever answers the watchdog's alarm of an overloaded machine, the first what runs; no task carries it.
  Written on 2027-01-01 (S2510): the GM has not gone through it.
- `review-tasks.md`, `review-promotion.md`, `review-changes.md` - the daily checklists for finished tasks, for promotions and for the changes that did not work out, seven questions, five and four, which the agent `process-review` answers
  from a report; no task carries them. Written on 2026-12-31 (F537.T04): the GM has not gone through them.
- `review-bugs.md` - the daily checklist for bugs filed against bugs fixed, four questions; the same agent answers it, no task carries it. Written on 2027-01-01 (F537.T25): the GM has not gone through it.
- `review-validation.md` - the daily checklist for validations and practice runs of it, seven questions; the same agent answers it where one took place, no task carries it. Written on 2027-01-01 (F537.T07): the GM has not gone through it.
- `review-start-load.md` - the monthly checklist for what loads into each main session, four words for each part and four questions; the same agent answers it, no task carries it. Written on
  2026-12-31 (S3442): the GM has not gone through it.
- `expected-times.md` - the five questions for saying how long a step of our tooling should take without having seen what it takes, and when such an
  estimate may be raised; the agent `step-estimate` answers it, no task carries it. Written on 2026-12-31 (537 T03): the GM has not gone through it.
- `types.md` (as signed, but for what Research means and for Token-efficiency: the GM, 2026-12-25) - the twelve types of work and the signs that suggest them: when a task's types are settled.
- `shapes.md` (as signed) - the four shapes of a feature, and how a task gets its feature's shape.
- `overhaul.md`, `changeover.md` (as signed) - the ten questions of each of those two shapes, answered once for the feature, by `make feature-shape`. `overhaul.md`
  also says which model each task runs on: read it as you file an overhaul's tasks (added 2026-12-29, S2863).
- `questions-1.md`, `questions-2.md`, `questions-2-again.md` (as signed) - every question collected, by type, with its source: when
  you write the list of a type that has none yet.

What the GM reviewed, and the checklists in use at the time, stay in 495's folder: `review.md` and `checklists-in-use.md`.
