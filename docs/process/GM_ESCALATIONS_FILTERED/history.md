## Every number of waiting tasks on the line is covered by named tasks (2027-01-02, S3814, `complaint_proved`)

- **Weighed**: a further attempt after S3098, S3782 and S3800, not enough because a case was left: `57 queued, 1 designated queued for a date` with the one named nowhere
  read 0.0. **The cause**: what the counter does not read passes as good, and it read one number of the line and stopped.
- **Taken**: `complaint_proved` served: every number on the line is looked at. What the words call queued beyond the named tasks is bad; a number, or words of waiting
  with none, that nobody can place leave the minute not known. On a copy of the log given such a second count, all 493.3 minutes went from good to bad.
- **Taken**: a number that counts no waiting task is known by its place in `.settings/status-line.jinja`, in `queued_shown/said.rs`. A new place on the line is not known
  until it is added there.
- **Taken**: `on hold: 97 research` is no count of the queue: the line calls those tasks held, in words of their own, and the GM had them off it by another message.
  The two categories alone pass; `on hold: 1 designated` does not.
- **Taken**: the whole line is kept in the log wherever the named tasks do not cover it, and is read again at each count.
- **Rejected**: any number that stands nobody knows where read as bad: one new word on the line would cry wolf, and its words are kept to be judged.
- **Measurements**: `measurements/2027-01-02/s3814-words/results.md`.
- **Reopens**: a way found to lower the figure with such tasks still on the line, such as one added into the hand-ins' own number, or the GM raising it again while it
  stands within its bar.

## A stop that names a task is judged by its own words, and the line's lag is told apart (2027-01-02, S3800, `complaint_proved`)

- **Weighed**: a further attempt after S3098 and S3782, not enough because a case was left: S2630's stop for ten runs, given a task's name, took the figure from
  59.8 to 0.7. **The cause**: what the counter does not read passes as good, and it never read a stop's reason.
- **Taken**: `complaint_proved` served: a stop whose words give a date, a count still to come or the GM's word is bad whatever task it names, open or closed.
- **Taken**: words that tell neither that nor a landing, and a stop with no words, are not known; 11 of the 40 real stops are so, 27 wait on their tasks.
- **Taken**: a task that stands on the line up to 120 seconds after its start or close is told beside the number; one that stands longer counts whole. The 87
  real lags ran from 5 to 56 seconds.
- **Rejected**: the lag measured by the line: in a busy hour tasks that start one after another would make one long lag.
- **Rejected**: every stop with a named landing read as a wait on it: a landing added to S2630's words would pass it.
- **Measurements**: `measurements/2027-01-02/s3800-words/results.md`.
- **Reopens**: a way found to lower the figure with such tasks still on the line, such as a condition in words that `stop.rs` does not list, or the GM raising it
  again while it stands within its bar.

## The queued count is known whatever its word, and a wait told in words counts (2027-01-02, S3782, `complaint_proved`)

- **Weighed**: a further attempt after S3098, not enough because a case was left: with `to come` for `queued` on the line its figure fell from 60.0 to 0.0, and a
  task whose wait is told in words took its minutes out of the hours. **The cause**: what could not be read passed as good, or was left out.
- **Taken**: `complaint_proved` served: a minute is judged by its counted tasks though no number is read, bad where one could not start and else not known.
- **Taken**: the count's own number is looked for on the line, whatever word is beside it. Another number there that is the same is taken for it, which hides no
  task that could not start.
- **Taken**: a wait in words counts as bad. One that names only tasks, or a time, is over once they are closed or it is past.
- **Rejected**: the last line withheld where such minutes are many: the share would be a guess, and the GM wants no such task in the count.
- **Rejected**: a builder's start as the end of a wait in words: the words may have been written since, by that builder's own stop.
- **Measurements**: `measurements/2027-01-02/s3782-words/results.md`.
- **Reopens**: a way found to lower the figure with such tasks still on the line, such as a wait told outside `(waits: ...)`, or the GM raising it again while it
  stands within its bar.

## A turn of a complaint's row first gives each untimed wrong number the time it goes by (2027-01-02, S3777, `complaint_proved`)

- **Weighed**: a further attempt after S3665, not enough because of a plain bug: `called_wrong` falls back on the row's `since`, which the landing of the task
  in `waits` moves past itself. **The cause**: a time that moves stood in for the time of an event.
- **Taken**: `turn` gives each wrong number with no `called` the outgoing `since`, so `complaint_proved` holds: a task that mended the counter opens the number.
- **Taken**: complaint #3, turned already, has the time of the commit that filed S2683 (d818f25446) written once.
- **Rejected**: the fallback dropped, so that an untimed number is always taken again: a task that landed before the verdict would open it.
- **Measurements**: `measurements/2027-01-02/s3777-untimed/results.md`.
- **Reopens**: a task that landed after a number was called wrong, mending its counter, refused `MENDED=`.

## A kind at high is set apart as the maps' only where its runs or its move show it (2027-01-02, S3780, `complaint_proved`)

- **Weighed**: a further attempt after S3018, not enough because a case was left: `escalation-check` at high with no run left the figure of `make high-effort`
  once its name was on `kinds-for-maps`, 1 becoming 0. **The cause**: a list that anyone may add to was taken as proof of what a kind is for.
- **Taken**: `complaint_proved` served: a kind of the list is set apart where it ran in the stretch and for the maps alone, or has moved to the map project since.
  One that neither shows counts and is named as doubtful.
- **Taken**: a move is the deletion of the agent's file by the one commit by which the maps left (d96f2db62bb), the file not back since. Its weakness: a later
  move is not seen until its commit is told in the code, so such a kind counts, which is wrong to the safe side.
- **Rejected**: any deletion as a move: an agent merely retired here would leave the figures of the days it stood at high.
- **Rejected**: a file of that name in the map project as a move: it keeps copies of our own agents, `escalation-check` among them.
- **Rejected**: the list dropped: `fix-check` left by the same commit, and stood in the list the GM complained of.
- **Measurements**: `measurements/2027-01-02/s3780-list/results.md`.
- **Reopens**: a way found to lower the figure with agents still at high on the list, or the GM raising it again while it stands within its bar.

## The complaint of chatter is counted by the rows it fills on the screen (2027-01-02, S2350, `complaint_proved`)

- **Weighed**: a further attempt after S1877 and those its own entry lists, not enough because a case was left: a text counted a line however far it wraps, and each call of a run that
  the screen draws as one row, so texts joined and calls chained passed it with every word still shown. **The cause**: both numbers before this
  one were made from the form of the transcript's records and never held against the screen.
- **Taken**: `complaint_proved` served: `make screen-rows`, on the same reading as `make screen-drawn`, counts rows at 100 columns (a GUESS). What draws a row was
  read off the Claude Code installed, 2.1.358, replaying the session's own minutes that the GM had pasted: a run of calls one row; a held Stop all of its
  hook's words; summaries of the thinking, files changed by a call and calls refused counted too, each on a line of its own.
- **Rejected**: `make screen-drawn` changed: it stands on the complaint's record as a number called wrong, and S1877's looks read it.
- **Rejected**: the screen itself recorded as it is drawn: it would say nothing of the hours already complained of.
- **Measurements**: `measurements/2027-01-02/s2350-screen-rows/results.md`.
- **Reopens**: a way found to lower the figure with the screen as full, a release of Claude Code that draws these otherwise, or the GM raising it again while it
  stands within its bar.

## A cause, or how a tool works, is told to the GM after a look at that very thing (2027-01-02, S2176, `cause_looked_at`)

- **Weighed**: a first attempt at this trouble, which S2164 measured and left: a model reader in three designs, each given the message and what the session had seen; and
  a written rule. **The cause**: what was told was inferred from something near it, so that it felt looked at.
- **Taken**: `cause_looked_at`, a line beside the one on "done" in `main-session.md`. In 8 of 14 statements taken back the thing claimed had not itself been looked at.
- **Rejected**: the reader. Of the 14 the designs held 4, 0 and 1. The first was wrong in at least 4 of 6 ordinary holds; the second, 4 of 7 right, costs 12 to 20 dollars a
  day and missed every known case; the third, at nearly its price, holds more that cannot be told.
- **Reopens**: what the session takes back not falling under 10 in 100 messages (a GUESS) by the looks; or a reader that catches the known cases at a few cents a message.
- **Measurements**: `measurements/2027-01-02/s2176-causes/results.md`.

## The complaint of needless recompiling has a number, the minutes a task that compiled spent on it (2027-01-02, S2132, `complaint_proved`)

- **Weighed**: a first number for complaint #2. `moved-s` of `make pace` is a mean over all finished tasks, holds our own crates alone, and read 0 before the crates were renamed.
- **Taken**: `complaint_proved` served: `make needless-compile` gives the minutes of libraries, ours and outside ones, and of tools that a finished task built with no need to, over the tasks that compiled.
- **Taken**: outside libraries are alike by cargo's own hash, since their lines hold no text. They were left out at first, and the plan's review found the number low for it: 0.15 where it is 0.20 over 24 hours, 0.15 where it is 0.25 over 6.
- **Taken**: the crates are read as they were named in those hours, here and in `make pace`.
- **Taken**: what is in no number stands beside it with its minutes: compiling due since others' work changed what a library stands on, tools built for a reason given, and tasks with no commit.
- **Rejected**: the mean over all finished tasks as the number: a run of tasks of documents would lower it with nothing mended. It is printed above.
- **Measurements**: `measurements/2027-01-02/s2132-needless/results.md`.
- **Reopens**: a way found to lower the figure with builders compiling as much again, or the GM raising it again while it stands within its bar.
