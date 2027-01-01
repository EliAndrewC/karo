# What became of the 183 unfinished process reviewer notes (S3370)

Measured 2026-12-31 by `unended.py` beside this page and `make note-marks`. All 183 marks were read (what is left, on whom it waits, why). For the 66 notes that a first pass
had let go, the GM's own words were read too, wherever the note quotes or points to them; 21 of those were then given another end. Notes with no end, by the script's rule (no task whose file names the note, and no
question for the GM): 166 before, 0 after.

Of the 183: 45 met since, 67 with a task, 9 with a question for the GM, 17 settled by his later words, 45 dropped by us with the reason. The 45 marked as met
were judged by nobody but the one who marked them: S3429 has them read a second time.

| theme | notes | what became of it |
|---|---|---|
| someone looks unasked at where the time goes | 14 | met: the daily review, `PROCESS_REVIEWED_DAILY` |
| what already stands is looked at again | 8 | met: the look every 30 days, first made by S2166 |
| slow tests, turns, comparisons, tables, rules and other tools asked for | 23 | met by what has landed |
| hooks, reviews and duties asked whether they earn their cost; the expedited route and how work is handed out | 11 | task S3427 |
| past faults put before our reviews, and review findings counted by class | 7 | task S3426 |
| the twelve small fixes kept aside | 1 | task S3428 |
| the review's own figures and conclusions, and long stretches of small changes | 4 | F537.T08 (they named F537.T11 until it closed the same evening without them) |
| validation: its time, its trend, and what is first found there | 5 | F537.T07 |
| where tasks come from, and opened against closed | 7 | S1222 |
| other work that had an open task already | 32 | that task, which names the note |
| how large a feature may grow | 5 | a question for the GM |
| other settings tried, warm builders, the rules read together, agreed rules, sampled messages | 14 | settled by the GM, 2026-12-31, 3:36 PM ET |
| what goes to other projects, a bar of 1 ms for a test, what runs again after a fix | 3 | settled by the GM's words in F532, F536 and F534 |
| how a failed batch is searched, mended and put out | 6 | dropped: F534 and the repair of a promotion mend it whole |
| details of wording, one-time asks of closed features, and asks with no gain to show | 39 | dropped, each mark with its reason |

Four more notes are of no theme and wait on the GM: RN-056, RN-230, RN-234 and RN-264.

## For the GM: what his plain words ask for, and nobody has settled

- RN-052, RN-092, RN-179, RN-181, RN-199: does the cap of 100 tasks in a feature stay? It was set until the process reviewer looked. What a builder reads in a feature's
  last third is 0.97 of what it reads in the first (S2179).
- RN-056: he wanted tasks that measure or review to leave a script that can be used again. Tasks that measure are asked for one; should tasks that review be asked too?
- RN-230: an account, from time to time, of whether our own tooling pays off beside a ready-made one such as Beads.
- RN-234: a standing reader that looks critically at the CLAUDE.md files.
- RN-264: named sets of settings, one for working off the backlog and one for critical fixes.

## The state `dropped`

`dropped-marks.jsonl` holds the marks of the 45 notes we let go ourselves. The state is new in this work, so the store takes them only once it has landed, by
`make note-mark TAKE=<this folder>/dropped-marks.jsonl`. Until then the 45 stand as `overtaken`, with a quotation that rules on none of them.

## What still read the notes to find work

The pick of the next task read `docs/process/reviewer-notes/` for the words "held for" and kept such a task back. It held one, 477 T31, which is closed. It is taken out.
Three decisions waited for the reviewer to weigh a note. `CODE_COMMENT_SAYS_WHY` now rests on its figures alone; `FEATURE_TASK_CAP` and `FOLDER_GUIDE_IS_AN_INDEX` wait on the GM's answer.

## The GM's answers, 2026-12-31, about 8:30 PM ET (verbatim)

1. The cap of 100 tasks: "I see no particular reason to either keep or eliminate this.  Our large features are no longer growing as they were since we do standalone tasks now.  If ripping it out will save time and tokens then we can do that, but I presume it mostly does't come up.  What do you recommend?" Decided on that: it goes.
2. A reusable script from review tasks (RN-056): "What do you think?  I'm not sure." Decided: no, turned down. A review is a judgment, and its repeatable part is already the make target that builds its bundle; a script demanded of each would be work for its own sake. A review task that did count something by hand is a measurement and owes one already.
3. An account of our tooling against a ready-made tool (RN-230), declined: "No, I don't want this."
4. A critical reader of the CLAUDE.md files (RN-234): "I'm not sure about "standing" but yes a periodic review to keep our "loaded into every orchestrator session" stuff under control seems like a good idea."
5. Modes of work (RN-264): "I'm indifferent about that as an implementation detail, but I certainly do want you as the orchestrator to recognize "modes" of working, e.g. "we have plenty of usage, so please just plow through the backlog" vs "restricted scheduler only working designated tasks" vs "we're already over our usage soft cap, so schedule tasks individually", etc."
