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

## The standard change's own filing answers for tokens and for its saving (2027-01-01, S3510, `tokens_asked`)

- **Weighed**: a further attempt after S3111, not enough because a case was left: it put the words "the builders' steps" into the filing of
  `make standard-change RUNS=`, and no test took that recipe through the filing. **The cause**: a filing written in a recipe is held to no
  question that `make task-add` asks. The new test, run on the old recipe, was refused twice: for `TOKENS=`, and for `BENEFIT=` by the "12.6 min" of the task's text.
- **Taken**: both answered no in the recipe, and a test that reads the recipe's filing and takes it through every ask, so a question added
  later is red there. It is the one filing written in a recipe (`grep 'task-add ' scripts`, 2027-01-01).
- **Rejected**: other words in the description: the text would still be refused for its minutes, and the next word asked about would stop it again.
- **Reopens**: a run of `make standard-change RUNS=` refused at its filing.

## A header value YAML would refuse is written quoted, and the open files are quoted once (2027-01-01, S3730, `form_refused`)

- **Weighed**: a further attempt after S3111, not enough because a case was left: it refused a colon in a new title and left the other header fields, so
  `description:` still showed the error (27 of the 54 open tasks numbered past S3600, counted 2027-01-01 by reading their headers). **The cause**:
  `task_file::written` put every value into the front matter as typed.
- **Taken**: `written` quotes a value YAML would refuse and `split` takes the quotes off by slicing; the open task files are quoted once. No word of
  theirs changes but an apostrophe, written `’` where a value also holds a double quote or a backslash.
- **Rejected**: taking the colons out of the open titles: they carry `(waits: ...)` and `[kind: ...]` clauses that are read, and `titled` cuts long ones.
- **Rejected**: quoting by escapes: every reader of a header would have to hold its own copy of each value.
- **Reopens**: a task page showing the error for a file a tool wrote, or a reader seen to take the quotes as part of a value.
