Tasks that share a list and a plan file conflict when two are filed at once, though neither has to do with the other.

- `one_file_a_task`: two filings that each add a file change nothing in common, so nobody has to merge them.
  - The name is the id alone because a title changes and an id does not.
  - A list of tasks written into `tasks.md` by hand is no task to any tool: `line_not_read`, below, names each such line, and its writer
    files it. It was once taken as lines, with no check to refuse it.
  - A note filed too late under a task becomes a file of its own at that task's tick, as its host is one.
- `standalone_task`: a feature is for work with a real goal and an end. General improvements have neither, so a spec and a task cap would
  be overhead for them. The refusal with neither `F=` nor `FORM=file` keeps a forgotten `F=` from making one.
  - The tools take the folder of the open standalone tasks as if it were a feature, so one road works both kinds. No listing of the
    features holds it.
  - Until the one move, the general work that was open before stands in the follow-up features. What the review of a landing batch finds
    is still filed in a feature by the lane (the tool that lands finished work): the one its change belongs to, or the lane's own.
    Why not as a standalone task, and whether the move ends it, is unexplained, no source saying.
- `header_fields_read`: the header is there so that tools can pick out what kind of task a file is, and what it waits on, without reading
  its prose. Ignoring what is unknown lets a field be added before any tool uses it.
  - The end line is looked for within a bound, or a file with no end line would have its whole text read as fields. The 40, `HEADER_LINES`,
    is a GUESS at some three times the fields a filing can write.
  - A bare number is refused in a field that names a task, since 118 could be a standalone task, a feature's or a feature.
- `type_owed`: the type is there to pick tasks by, and one task without it is missed by every such pick.
  - The move of `specs/` labeled every task then open, so every open task owes one. That a finished one owes none is unexplained, no source giving a
    reason.
  - A tool that files a task cannot be asked, so it takes the type its line's signs show. Where they show none, three have an answer in
    what the task is: one for owed research claims is `Map`, where the list puts the claims; a conversion's close-out is `Rule text`, as
    it names a process decision; a late note takes its host's type, being part of that work. A tier review's finding is not filed, and its
    reader is given the command.
  - A line from a tree cut before the move, with no sign, lands without a type and is listed as malformed: refusing it would hold a
    landing with nobody to ask, and a guessed type would look right.
- `subject_asked`: Speed-up and Move say what is done to a thing. Filed alone, the thing's own questions are never asked: 8 of the 181 tasks
  typed on 2026-12-25 were Speed-up alone.
- `labels_looked_at`: a wrong type is seen by nobody, since the task is worked all the same and only its questions are missing. One task cut a
  report's memory and was never asked what the work should take: it was filed before a type was asked, and the move of `specs/` typed it
  Measurement by its words.
- `speed_up_asked`: a speed-up is asked questions no other type is, what the work should take among them, and one filed as only a Hook or
  a Check never meets them. The page of types said so already, but nothing showed it at the filing.
  - It is asked and not guessed, since most lines that speak of minutes tell what a fault cost and are no speed-up.
  - A program's filing cannot answer, so a close-out's filings carry their `SPEEDUP=no` with them.
- `tokens_asked`: the GM's words, "Is `token-efficiency` a type of task and/or feature label? It should be". Such work was filed as a
  Speed-up or by its subject alone, and was never asked whose tokens it saves or what is lost where less is read.
  - A program's `SPEEDUP=no` answers this too: a close-out's title, a failed test's name and a figure the watchdog quotes are its own words,
    and it has nobody to ask.
  - A step or a wait less is fewer turns, and its task seldom says so: five such were missed by a search for the tasks that save tokens.
- `compiler_asked`: only a task whose line says so goes to a builder that compiles nothing, and the kind on the line was whatever its filer
  typed, so work on documents held a compiling builder's place.
  - On a disagreement the kind typed stands, since a task sent to a compiling builder without need costs a place, and one sent to a light
    tree wrongly is turned back and costs a second builder.
  - Which files a light tree may change is read by its hand-in's own rule, so that the filing and the hand-in cannot differ.
- `long_docs_apart`: the GM's reason for a documentation task is that it saves a compiler. Where one is needed anyway, splitting saves
  nothing unless the documentation is long enough to keep that builder from other work.
- `malformed_reported`: a task dropped from a list because its file does not read is work nobody knows is open.
  - A known field given twice is malformed, since no tool could tell which value was meant.
- `line_not_read`: the open tasks moved once, by a script, and no tree or commit from before the move is left to bring a line in. While
  both forms were read, every reader and writer did its work twice, and a mistake in one of the two went unseen. A line that no tool reads
  would be work nobody knows is open, so the check names it. A plan section was the same: one written in both places was shown
  to a builder and a reviewer as one text, and an edit of either left the other standing.
- `purpose_asked`: with nothing in the file that says what the result is for, its numbers are all a builder has to build to, and the session's own read as
  the GM's. It is asked at filing because whoever files has the GM's words at hand. Its limit: a title that does not name them is not asked.
- `need_asked`: both question lists ask if a step is needed, but only as a builder starts, and by then the task has a place in the queue and someone at
  work. The fastest step is the one not run, so it is asked where the wish to make it faster is written down.
- `no_list_in_open`: a list beside the files looks like the place where the tasks stand, as the GM read it, and it held a line on archiving
  that was no longer so. What it still held has a place of its own: the GM's review in the rows that wait on him, the occasions in the plan.
- `form_refused`: 770 of 776 titles were long because nothing said so as they were filed. A colon in a header's value makes GitHub head the page with
  "Error in user YAML", which the GM asked on 2026-12-30 to be made less common, "since it's annoying for me to see it". A program has nobody to read a
  refusal, so its words are put in form before they are filed, or what it found would be lost.
- `three_parts`: the GM, 2026-12-30: "title is for 'what is this', title + description is for 'enough to understand the task and know whether another
  task would duplicate it'", and the details for what "anyone searching/listing tasks for high-level reviews will not" need. Every list and every
  message that named a task carried its whole title, so all who listed tasks read what only a builder needs. A task's one line has title and
  description with ` [description] ` between, so a new reader by words loses nothing by default, and one that lists must cut it (`task_words::shown`).

  | reader | reads |
  |---|---|
  | `make task-files`, the regression list, the step-back bundle, `make task-start`'s refusal, `make ttt`, a filing that is a small mend (`trivial.rs`) | title |
  | the duplicate search at filing (`carried.rs`, `watched.rs`), the words of `make designate`, waits and days read from words, what the GM called out, the questions `speed_up_asked`, `tokens_asked` and `compiler_asked`, a builder's model, a task's side in the split, the look at types, the daily asking | title, description |
  | `purpose_asked`, the question of priority (`PRIORITY=`), the note on a wide task, the plan review's request, the builder (its task's file and `make plan-section`) | title, description, details |
  | the hint of files in common | of the new filing all three and `FILES=`; of the open tasks title, description and header (`touches`) |
