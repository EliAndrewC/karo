# S3439: its answers to the Lane questions

Moved whole from `specs/closed/standalone-tasks/S3439.md` by S3506, to keep that file within the 20,000-byte bar.

### S3439 Questions: Lane, changed (docs/process/question-lists/lane.md)

How to answer: docs/process/question-lists/answering.md. What settles each: `make plan-section T=S3439 LISTS=1`. Asked: 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11.

1. **Is it what the GM asked for, and has he already ruled on it?**
   - **Answer**: His words of 2026-12-31: "I would hope that choosing the next task would be a just tiny, tiny fraction of a second"; what is built is that pick without reading again what did not move. Searched: `make settled ASK="pick from the kept ranking reads whole state kept by its files"`: NEVER TRIED; and the entries at the rule, where S850 keeps two answers in this way.
2. **If it stops, or never finishes, what notices?**
   - **Answer**: Nothing new runs. An answer is made inside the pick; if that panics, the sweep is said and run again (`a_sweep_that_panics_is_said_and_the_next_one_runs`), and a runner gone is `make watchdog`'s. An answer wrongly kept ends at 60 s (`an_answer_lapses_whatever_its_print_says`).
3. **Can it wait forever on another rule, or on its own fix?**
   - **Answer**: It waits for git and file reads, and for no tree, builder or repair; `Lasting::get` reads with nothing locked, so one thread never waits on another's reading. For it waits the pick. Nothing is on both lists. Its own fix lands through the same picks, which 60 s of an old answer slow and do not stop.
4. **When one change is stopped, do the others still land?**
   - **Answer**: It stops no change: it says which tasks may start. `every_free_tree_s_start_is_under_way_at_once` shows each free tree given its own start; a wrong answer would cost one refused brief, and the next pick goes on.
5. **Does urgent work still get through quickly?**
   - **Answer**: It alters no order: `what_the_runner_keeps_gives_the_ranking_a_command_makes_after_every_move` holds the runner's ranking equal to a command's after a filing, a move of `develop`, a hold, a task held off and a repair, which comes first of all.
6. **Does everything handed over arrive whole, even if a run is cut short?**
   - **Answer**: What is kept is in memory and written nowhere, so a pick cut short loses nothing: an answer is put away only once whole (`Lasting::get`). Several at once: the same test moves several tasks and compares the whole rankings.
7. **How often is work sent back or rescued by hand, and is the cause built in?**
   - **Answer**: `lane.jsonl` since 2026-12-13: 3,692 lines of `run-dispatch`, 761 of `run-refused`; `gaps.py` from 2026-12-31T23:30Z: 0.0 briefs refused a hundred starts. This fault sends nothing back; it is time lost.
8. **Is each check at the right stage, and run again only for what a fix touched?**
   - **Answer**: It adds no check and moves none. A wrong pick is caught where it was: the brief refuses a closed or held task (question 4).
9. **What does it add to the time a change takes to land?**
   - **Answer**: It takes from the time before a task starts and adds nothing to a landing: pass to tree taken, median 7 s, 90th percentile 44 s (`parts.py`, 59 places from 2026-12-31T23:30Z); no reading of a month ago exists. It holds nothing shared. Who is told if it slows: the `looks` trigger of S3439.
10. **What will show whether it works, and when do we look?**
   - **Answer**: The `looks` trigger of S3439 in `ident.json`, a day after the landing: 7 s today, a miss above 6. To take it out: a task briefed that a command's own ranking would have held back. Values in the code: none new.
11. **What would someone who sees only its words take to be so?**
   - **Answer**: No words are new: no line, notice or status says what was kept. The card's line of `runner_dispatches` now adds that what a pick reads beside the ranking is kept while its files stand, which is so in the runner.
