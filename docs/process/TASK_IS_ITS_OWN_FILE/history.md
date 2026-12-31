## No form files a line (2026-12-25, 498 T36)

- **Weighed**: `FORM=line` kept until nothing reads a line, or taken out once the one move was made.
- **Rejected**: kept: every open task is a file since 498 T13, so no filing needs a line, and one filed so would be lost once the readers of
  lines go (498 T36's plan section).
- **Taken**: `one_file_a_task` with no exception, and `line_still_read`, now of work from before the move alone.
- **Reopens**: nothing foreseen.

## A type owed by every open task (2026-12-26, 498 T14)

- **Weighed**: the tree asked for its layout before a type is owed, or a type owed by every open task's file.
- **Rejected**: the layout asked: no tree a tool works in has the old one (498 plan D4's two commands printed nothing).
- **Taken**: `type_owed` with no condition.
- **Reopens**: nothing foreseen.

## A class mark given as 0 is a no (2026-12-26, S86)

- **Weighed**: `make task-add` read `DETECTION=0`, `PERF=0` and `BUGFIX=0` as yes, since its recipe asked only whether the variable was
  set: 29 standalone tasks of 2026-12-25 were ranked ahead of ordinary work by it (the count is `S86`'s). `BLOCKING=0` alone was a no.
- **Taken**: `mark_yes_or_no`.
- **Rejected**: the 0 taken out in the recipe, as `BLOCKING`'s was: `DETECTION=no` would still be a yes.
- **Reopens**: nothing foreseen.

## An open task's line is read by nothing (2026-12-26, S1950)

- **Weighed**: the reading of an open task's line kept beside its file's, or taken out of every reader. Counted that day, 178 open task
  boxes stood in `tasks.md` files, every one in a closed feature (`git grep -cE '^- \[ \] T[0-9]' -- 'specs/**/tasks.md'`).
- **Taken**: `line_not_read`, in place of `line_still_read`; ticked lines stay read, since closed features keep theirs there.
- **Rejected**: the line dropped with nothing said: one written by hand would be work nobody knows is open, so `make spec-lint` names it, which also
  answers S1486, the first list of a feature written by hand.
- **Reopens**: nothing foreseen.

## An open task's plan section is read from its file alone (2026-12-26, S2014)

- **Weighed**: the reading of an open task's section in `plan.md` or `plan/` kept beside its file's text, or taken out of every reader. That
  day four such sections stood there, all of feature 503 (T71, T74, T76, T77), and were moved into their files; two repairs' of
  ticked tasks stood there too (503 T108, 529 T09) (`git grep -nE '^###? [ST][0-9]+'` over the open features' plans).
- **Taken**: `line_not_read` widened to the section; `make spec-lint` names one left in the plan. `make file-staged` no longer files a
  changed `plan.md` as `make task-add`'s own: no filing has written there since S1950.
- **Rejected**: no section read from `plan.md` at all: a repair of a ticked task writes its own there (`docs/instructions/builder/fix.md`).
- **Rejected**: the section's old versions hidden too: the history of a plan (`plan/history.rs`) still shows what stood there, since it is read
  for what a review saw.
- **Reopens**: nothing foreseen.

## A task's own section is read where its feature has no plan.md (2026-12-26, S2088)

- **Weighed**: a first attempt at this trouble: S2014 brought it out and did not set out to mend it. The Stop hook's walk of performance work
  (`readings::open_where`) read no section unless `plan.md` stood, a gate from 451 T313 that hid nothing while sections stood in that file.
  check-4218 was red by it. The test's fixture alone mended, or the walk too.
- **Taken**: `line_not_read` as it stands, kept by the walk (`readings/marked.rs`): it asks for no `plan.md`. The test writes the heading into the task's file.
- **Rejected**: an empty `plan.md` in the fixture: the test would pass while the walk stayed blind. S2073 landed
  that first, for the red; it is taken out here.
- **Reopens**: another reader found that passes over a task's section for want of a `plan.md`, beside the two that S2094 holds
  (`spec_dir::has_plan`, `task_withdraw.rs`).

## No list of tasks in an open feature (2026-12-26, S1536)

- **Weighed**: the lists kept for the GM's review box and the `## Occasions` section, or taken out of every open feature. On 2026-12-25 the GM
  said: "I just looked at a couple of features, and I see we have both tasks.md and tasksdone.md, which is not how that works". Seven open
  features still had a `tasks.md` on 2026-12-26 and none a `tasks-done.md` (`ls specs/open/features/*/tasks.md`).
- **Taken**: `no_list_in_open`. The occasions of 417, 444 and 452 moved into their `plan.md`, where the review check reads them; the seven
  files went. What asked for a `tasks.md` to know a feature by asks for its tasks: the push's plan review had passed over a feature without one.
- **Rejected**: the lists of closed features deleted too: they hold the tasks ticked while a task was a line.
- **Reopens**: a note about a whole feature that has no place in its plan or spec.

## The tools of an open feature's list go where nothing can bring one (2026-12-26, S2100)

- **Weighed**: a further attempt after 477 T221 to T235, 477 T08 and S1537, not enough because their rules served a list that S1536 took
  away. All of the tools it left out at once, or each where no commit of before
  S1536 can still reach it.
- **Taken**: `no_list_in_open` as it stands. The merge of `staging` and `develop`, the tick and the close know no list any more. A finished
  feature left open is known by having no open task, where `closing_report::unclosed` looked for the GM's box and so named none.
- **Rejected**: the carry's rules out now: main still lacks S1536, and a taking of main stopped on a `tasks.md` as late as 2026-12-18
  (figures: `UNFINISHED_CARRY_LANDS_NOTHING`'s entry of this task). S2110 holds them, S2111 the eject's untick of a line.
- **Reopens**: `origin/main` holds S1536.

## An eject puts no line back (2026-12-27, S2111)

- **Weighed**: a further attempt after S1536 and S2100, not enough because the first took out the lists and not what writes them, and
  the second left the eject's untick of a line (477 T354) to a task of its own. Out now, or
  once `origin/main` holds S1536, as the carry's rules wait.
- **Taken**: `no_list_in_open` as it stands, out now. Every eject acts on `staging` and reverts only what `develop` lacks
  (`eject_revert/develop.rs`), and no commit of `staging` that `develop` lacks touched a list on 2026-12-27
  (`git log develop..staging -- 'specs/**/tasks.md' 'specs/**/tasks-done.md'` printed nothing). How far `main` is behind has no part in it.
  A task ticked as a line stays ticked and is named `ticked`.
- **Taken**: an untick reads `plan.md` and its parts alone for a section its tick archived. It had read the task's own file as one, so an
  older archived section of that task was moved into the open plan.
- **Rejected**: the line put back where the feature is closed: the untick opens that feature again, and its list with it.
- **Reopens**: an `eject` line of the lane's log that names a task as `ticked` and not as `unticked`, its tick in the change or after it.

## A filing refused for its type is told the sorts of any it may take (2026-12-27, S1850)

- **Weighed**: a further attempt after S1562, not enough because of a plain bug: it told the sorts of the types a line shows and not of the
  type its filer then took, did not say that
  a Move or a Speed-up cannot stand alone, and printed no line where a sort was given for one type of two. On 2026-12-26 at 04:37Z a filing of `Move` was
  refused for a second type, for the sort of Move, then for the sort of Lane, and seven more filings that day were refused for a sort
  after a refusal for their type (the sessions' transcripts).
- **Taken**: `refused_in_one`, as it stands now.
- **Rejected**: the sorts of the types the line shows alone: four filings of 2026-12-26 refused for a type then took one the
  line did not show, three of them Check, and were refused for its sort.
- **Reopens**: a filing by hand refused for a sort after it was refused for its type.

## A task's own section is read with no plan.md by every reader (2026-12-28, S2094)

- **Weighed**: a further attempt after S2088, not enough because other: it mended one reader of several, the Stop hook's walk, and filed the
  rest here. The cause: a reader took a missing `plan.md` for a missing section. A `plan.md` asked of every feature, or that question taken out of the readers.
- **Taken**: `line_not_read` as it stands, kept by the one question the readers share (`spec_dir::has_plan`), by the withdrawal, which passed
  over the standalone tasks' sections too, and by the plan crate's one read of a plan (`once::read`), which S2094 did not name.
- **Taken**: a withdrawal refuses only text written in since the filing. Of 213 standalone tasks withdrawn since 2026-12-25, 10 held text that
  was no template and 9 of those held what they were filed with, as 86 of 114 open ones do: a finding the runner wrote, not work.
- **Rejected**: the plan stage dropped for a feature with no `plan.md`: that the feature owes one is still said at a tick (`once::plan_bytes`).
- **Reopens**: a task said to have no section, or withdrawn, while its file holds a filled one.

## A filing that takes a step or a wait off a builder is asked about tokens (2026-12-28, S2638, `tokens_asked`)

- **Weighed**: a further attempt after S1816, not enough because the rule was too loose: it asked only of the words token, context and prompt
  cache, and work that ends a turn seldom says one. Of ten open tasks that save tokens, five said nothing of them where a program looks.
- **Weighed**: a program's own filing asked too, or given the type where it is made. It has nobody to ask, and the watchdog's was refused for
  want of the answer four times from 2026-12-26 to 28 (S1997).
- **Taken**: `tokens_asked` as it now reads, and the type on nine open tasks. The watchdog's word answers for itself, and its filing of a step
  to take out, and that of a busy day, carry the type.
- **Rejected**: `wait` or `step` alone: 274 and 230 of the 2,033 titles read by script on 2026-12-28 hold them, mostly of tests, locks and
  tasks that wait on others. The words taken ask 52 beside the 88 asked before; of the 16 of those that are open, 9 save tokens.
- **Reopens**: of the filings asked by the new words and answered, fewer than 1 in 10 given the type (a GUESS); or an open task found that takes a step or a wait
  off builders or agents and neither has the type nor was asked.

## A bug's task says how bad the bug is (2026-12-28, S2665, `severity_said`)

- **Weighed**: a further attempt after 501 T23, S86, 471 T18 and 529 T14, not enough because a question was missing: they asked where a bug ranks, whether it
  is one and what brought it in, and none how bad it was. A bug said `bugfix: yes` and no more. The GM, 2026-12-28: "an edge case that has not actually come up but could
  ... is itself categorically different than something that causes real headaches for us", and "I do not want to just cargo cult those
  things, especially if severity as its own field ends up being more overhead than what we actually need".
- **Taken**: `severity_said`, the word in place of the 1, so that no question is added; `BLOCKING=`, asked of every bug until now, is
  asked of none. What caused it is written as `REGRESSES=` writes it. `make task-time` counts each word apart.
- **Rejected**: `bugfix: major` in place of `bugfix: yes`: every reader of the class, those of old measurements too, asks for `yes`.
- **Rejected**: a severity asked of a `KIND=local/` filing with no `BUGFIX=`: a question added.
- **Reopens**: once 50 bugs are filed with it, of twenty read by another more than 4 would be given another word (a GUESS), or nothing reads the field.

## A speed-up says what needs the step, and until when (2026-12-29, S2906, `need_asked`)

- **Weighed**: a further attempt after S1100, not enough because a question was missing: question 1 of the Speed-up list, its answer to RN-217, asks if the step
  can be avoided, but only as a builder starts, and not until when it is needed. S2816 was in the queue by then. The ask is the GM's of 2026-12-29,
  recorded in S2906's title.
- **Weighed**: 292 tasks filed as Speed-up, 26 of them withdrawn, read by script and by their reasons on 2026-12-29: S2816 alone went for a need about to end.
  Four more (S971, S980, S987, S1052) were of a thing gone when they were read again.
- **Taken**: `need_asked`: one field, both halves owed, kept in the task's header where its builder reads it.
- **Rejected**: asked only where the words name a check or a step: the type is there already, and a hook or a wait can end as a check does.
- **Rejected**: a filing refused where `until` names an open task: a step paid for daily may be worth a small cut before it goes.
- **Reopens**: a speed-up withdrawn because its step went, whose `needed` said `for good`; or, of twenty filed, over 4 whose first half says only that the
  step would not run (a GUESS).

## A task of the GM's words says what they want it for (2026-12-30, S3097, `purpose_asked`)

- **Weighed**: a first attempt at the filing; the other half is `QUESTIONS_ANSWERED_IN_PROPORTION.purpose_above_numbers`. S3043's title held "at most six
  bullets" and "5,000 characters", the session's own, and three tasks were built to them.
- **Weighed**: who is asked. Of the last 300 standalone tasks 59 name the GM in the title, 35 of them quoting; 2 more quote them in the text alone.
- **Taken**: `purpose_asked`: one field, both halves owed, asked where title or text shows it and first in the header, where a builder reads.
- **Rejected**: asked of every filing: four in five name nobody, and question 4 of the Aim list is asked of them all.
- **Rejected**: refusing `GUESS: none` where the title holds a number: most are days, ids and counts.
- **Reopens**: a task built to a number of ours whose `purpose` said `GUESS: none`; or of twenty titles asked, over half answered `no:` (a GUESS).

## A task has a title, a description and details (2026-12-30, S3110, `three_parts`)

- **Weighed**: a first attempt: no entry here is on a title's length (`make rule-history RULE=one_file_a_task`). The GM, that day: "picking an
  arbitrary limit is probably better than >2000-character titles". Of 776 open standalone tasks the middle title had 547 characters, a tenth
  over 956, the longest 2,030, and 770 over 120 (a script over their files).
- **Weighed**: placed by `docs/process/placement-checklist.md`: here, since what a header holds and what a filing is asked are weighed with it. `SMALL_FILING_TOLD_TO_FOLD`:
  neither the same rule nor weighed together.
- **Weighed**: where the lengths come from. Common practice, read through search summaries and not the pages: a bug title to about 80 characters since
  lists cut the rest (bugnet.io); most Launchpad bugs under 66 (its developers' list); a git subject 50 to 72 with the why apart (cwiki.apache.org).
  80 follows these. 120 is ours, where our own tools cut a title at 80, 100 or 120; 800 is ours too. Both are GUESSES.
- **Taken**: `three_parts`. The description is a header field, since the tools that read a task's words read its header; the details stand before the section's
  heading, which the plan review already takes as what was asked.
- **Rejected**: the line with the title alone, each reader by words fetching the description: over forty places read that line, and one missed would be a duplicate
  or a wait passed over in silence.
- **Rejected**: old tasks rewritten: their titles are read whole and cut in lists.
- **Rejected**: a long title refused in this change: the programs that file still write one, and their filings would be lost (S3114).
- **Reopens**: a duplicate filed because a reader saw a title alone; or, of ten tasks filed, over 2 whose title and description do not tell what the task is (a GUESS).

## A title out of form is refused, and programs file in form (2026-12-30, S3111, `form_refused`, `three_parts`)

- **Weighed**: a further attempt after S3110, not enough because nothing enforced the rule: it gave the parts their places the same day and refused
  nothing, since the programs still filed one long title, so whoever did not know of them went on as before.
- **Weighed**: the GM, 2026-12-30: "I think we should have our titles not contain `:` characters as a general rule to make this error less common". Only a
  colon and a space make the error; the rule is theirs, every colon.
- **Weighed**: the GM of the colon, later that day: "I don't need the error to be impossible. It's not worth a huge amount of effort to make it never happen."
- **Taken**: `form_refused`: a title past 120 characters or with a colon, a missing description, and one past 800, all told in one refusal. The words of
  each program that files are put into form by one pair of functions; `titled` cuts the parts a program does not choose, a test's name or a finding.
- **Taken**: a `(waits: <time>)` clause stands at the description's end, for it holds a colon. A clause that ends a title before a description is read
  too: since S3110 such a line was read as waiting on nothing.
- **Rejected**: a program's long title cut by `make task-add` itself: a person's would be cut unseen in the same way, and end in the middle of its sense.
- **Rejected**: an escape: a title can always be shortened, and what is taken out has two places to go.
- **Rejected**: the other header fields, whose colons GitHub refuses as well, and the files that stand: another task's, as the GM's words are on titles.
- **Reopens**: a finding of a program's lost to the refusal; or, of ten tasks filed, over 2 whose title, cut or not, does not tell what the task is (a GUESS).

## The second look at how rightly new tasks are typed (2026-12-30, S2689, `labels_looked_at`)

- **Taken**: 100 tasks read blind: 37 right, 41 incomplete, 18 wrong, 4 the reader's miss (`measurements.jsonl`), against 74, 24, 32 and
  51 of 181 at the first look. The two do not compare well. The reader now ruled for the filing in 4 of 63 differences against 51 of 107
  then, and 6 of the 18 wrong are late notes that carry their host's types.
- **Weighed**: a further attempt after S1711, not enough because its words in `types.md` reach no filing. Whether its changes helped: `subject_asked` did: every Move or Speed-up filed alone is of 2026-12-25 or a feature's own
  list, none among the later standalone tasks of the sample. The words added to `types.md` did less: a missed Review, a builder's
  start filed as Lane and a removal with no Move were all seen again. No tool reads that page, so its words do not reach a filing.
- **Taken**: of the causes seen twice, a late note split off at a tick takes its host's types (filed as code). A Review missed beside a Hook or a
  Check, and a fault of `make pace` filed as Lane: one line each in `types.md`. Token-efficiency missed on fewer wakes: mended since by
  `tokens_asked`. A removal with no Move: the words stand already, and those in the sample were filed on 2026-12-25.
- **Measurements**: about 10 minutes, and about 150,000 tokens read and written (a GUESS from the sizes of the sample and the differences).
  - `measurements/results/2026-12-30-look-1798686323/`: the 100 tasks' rows. Conclusion: the figures and causes above.

## The kind of a program's filing is no longer read off its files (2026-12-31, F534.T06, `compiler_asked`)

- **Weighed**: a first attempt: the card's sentence that such a filing is `docs` where each file it names is a document. **The cause**: 534 T02 took out the review
  whose findings were filed so; `names_documents` was left with no caller but tests.
- **Taken**: that sentence and its code out.
- **Reopens**: a program's filing refused for want of the answer.
