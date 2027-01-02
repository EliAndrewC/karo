Findings reach the GM through a check, and a question, offer, promise or fault with its reason or fix beside it

- `review_filtered`: a `settlement-review`, `building-review` or `size-audit`, agents of the map project's, that the session dispatches owes the filter, an
  `escalation-check` dispatched on the draft. Once the review is back, the turn's end is refused, once a review, until the filter
  is dispatched: only for the session that dispatched the review or that it came back to, and only where it came back since the GM last wrote. Relaying nothing: dispatch the review with `ESCALATION_OK="<why>"` in its prompt.
- `disposed_review_passes`: a returned review whose own ledger rows dispose of every finding owes no filter. A row from
  2026-10-11 on says how each was disposed: fixed, verified, accepted with a reason, filed, or nothing found (the row
  names no finding, or its verdict is clean). One left for the GM still owes the filter.
- `question_filtered`: a question or a choice put to the GM says beside it why the session could not decide it: the decision or rule it looked up, by
  its name, that does not cover it, or what they authorized that does not reach it. "I'd say yes" is no reason. A final message that asks with none
  wakes the session some seconds after the turn's end, once a message, and is not held back. A message that answers the GM is read, and of the
  others one whose words may ask, offer, promise or own a slip. Not read for it: a question `escalation-check` read this turn, or one named by the id of a kept
  or an `urgent` question. A model reads. What
  the GM keeps for himself, told as his, is no question (what goes on his list of work, a pause of his, a plan for his comments, a talk to come). Each refusal that
  judges a message, and each summary of the conversation, is followed by the five lines on how one is written, and each prompt of the GM's own by one
  on what the answer must hold. A sentence held that points back ("still open from my last message") is ruled on again with the earlier messages, which
  may hold its reason or its fix. No escape: where they are wrong, do nothing and say
  nothing of it.
- `offer_significant`: an offer to undo or change what is decided is read as a question is, and says why the session could not settle it; else tell the
  decision as made. A line on the usage cap that asks for a new number is no offer. No escape.
- `required_fix_cut`: the filter cuts an item whose only choice is whether to carry out a fix the work cannot move on without;
  the session carries it out. No escape.
- `answered_question_cut`: the filter cuts a question that our documentation or history already answers; the session does as they
  say. Where it has a specific reason not to, the departure and its reason are the item, judged as any other. No escape.
- `one_off_owed`: a turn that puts a one-off off (`I'll amend X once it lands`) is held until `make owe NOTE= WHEN=` has it on the owed
  list. It passes where a background job or agent, a hand session it started or a task filed that turn carries the work. Already done:
  `make stop-pass RULE=owed WHY=`, the reason under 100 characters (GUESS). An item past its date holds one Stop, an hour (GUESS) or more after it was written, and another only once its words or
  time change; every prompt's lines name it, however many are due, until `make owed-done ID=`; no escape. None is held while an agent, a
  quiet job or a shell of the session's that names or closes it runs (three hours at most, GUESS). A filing put off is held too: file it in that turn, since `make owe` refuses it
  (`COORDINATOR_KEPT_AWAKE.wait_for_conditions`).
- `gm_news_kept`: a helper's `GM:` line (`COORDINATOR_KEPT_AWAKE.desk_answers_first`) is written on the owed list by the runner and wakes nobody;
  `GM NOW:`, for work that stands still, is written there and then wakes the session. News on a matter already there, by half (GUESS) of the
  shorter text's words, or a third (GUESS) where both name one clock time, takes its place; news on a matter told within the hour (GUESS) is
  marked to tell only what is new, and the very words told are not laid again. It is told at the GM's next message, whose prompt names all of it, or 4 hours (GUESS) on. It leaves the list by itself, at the Stop of a turn that showed the GM a message with a third (GUESS) of its words or more, and where it
  asks something, a question with a third of that question's: any text of the turn, whoever started it. Told without that question it stays, and says so. News they have answered
  closes by `make owed-done ID= ANSWERED="<their words>"`: two words or more of a message of theirs since it came, or all of one, looked up in the
  transcripts; or, answered in another session, words of that session's message that name the GM. Said before the item was written, it closes by the same with
  `WHEN=<utc of their message>`. `NOTE=` alone is refused. Once due it is named first at every prompt, and holds one Stop as any due item. A helper
  holds a question for the GM against all they wrote in the last 24 hours (GUESS; `make gm-said`) before it writes it, and writes none they have answered.
- `standing_change_ruled`: a promised lasting change in how the session works (`from now on I ...`) names what holds it, a task, a tool, a setting or
  a written rule, or says that it is an intention and no guarantee. One that does neither wakes the session as a question does. What ends, or
  belongs to one job, is no such promise.
- `lapse_mended`: a final message that admits a lapse of the session's own, or names a fault of a tool or a process, and says nothing that mends it
  wakes the session with the sentence. A second read rules on each such sentence and each promise first, and what it passes wakes nobody and is logged. Tell him the fix in hand, the task that holds it, or why nothing is owed. No escape.
- `lapse_not_repeated`: a final message in which the session owns that it forgot, missed, never checked or told late names what will do it the next
  time: a task, a tool, a setting, a written rule, or why nothing is owed. This one case mended does not answer it. So
  too a thing it had called done, started or moved that was not, because its command did nothing, failed or broke off. In a turn the GM did not start, words that
  own a slip (`lapse/slip.rs`) have the message read. One that names none wakes the session by the same two reads. No escape.
- `cause_looked_at`: why something happened, or how a tool, a rule or a procedure works, is told to the GM only after a look at that very thing (the code,
  the log, the rule's page, a message read to its end), or is said to be not looked at. Something near it, one case of it or a helper's word is no such look. Held by
  nothing but the session: a reader of its messages was tried and not built.
- `correction_names_question`: where the GM's own words correct the aim or the way of a piece of work, models say so once the turn has
  ended and a row opens in a kept record (`make question-misses`). It wakes nobody and holds no Stop. At most once a day the lane's runner
  starts one helper (`question-miss`), which answers every open row by `make question-miss`: the question of `docs/process/question-lists/`
  that should have caught it, or a name for one that no list asks yet (`new-<words>`), and why it missed; the task, where more than words is
  needed; the row whose cause it shares (`JOIN=`); or, as `NONE=`,
  why his words correct nothing. A row open two days files a task, helper or none. The answers are one page, its path told to the
  session once. The same correction said again within a day joins its row. The builder that mends a
  showstopper, critical or major bug names the question that should have caught it, or `none`, on a line of its hand-in, and that is a miss
  too. At a question's second miss, one of them the GM's, or its third of bugs alone, the helper gives it new words, or adds it. That is a LIGHT
  edit: a question said more clearly, or a reminder with no tool or measurement of its own. A day's light edits are one commit with a
  short history entry, and owe no task, no plan section, no plan review and no look. All else is FULL and a task: a step that runs a tool or takes a
  measurement, a new list, a rule changed. A question reworded twice that misses again goes to the session.
- `complaint_proved`: a complaint of the GM's is closed by a test of what they see, never by its fixes landing. Where two reads of their words
  agree that they complain of what they see again and again, a row opens in a kept record (`make complaints`), or the one on record is raised
  again. Each moment is a message of theirs, found in the transcript, at its own time: words that are not in it are refused, and
  a moment that held wrong ones takes the right ones. Its number is chosen before any fix, runs at each moment they complained, and is refused where it calls one good; a reader who did
  not choose it then looks for the cheapest change that would pass it and leave them as annoyed. Only then are its sources counted, each with its
  task or why it is left. Once every task is ticked on `develop` the number is taken again by itself; past its bar the row goes back to its
  sources, and within it a reader who built none of it sets out to prove the thing not done. Only that reader's `DONE` closes it, or the GM's own
  word drops it. Raised again after its number passed, it starts over, and that number is refused. The lane's runner starts the two agents
  (`complaint-count`, `complaint-read`) and wakes nobody. No message closes one, and none is held for its words.
- `unasked_turn_quiet`: the GM is shown everything the session writes, in a turn they did not start (a job's end, a hook's wake, a timer, a
  message of another session or of a helper) as in their own: no hook takes a word off the screen. Where such a turn opens, the prompt
  hook tells the session so, and to say only what is news to them, else to end in a word. The Stop rules here judge every such message. Its
  quiet is made by fewer wakes: `make screen-turns` counts the turns an hour that drew a line, `make session-turns` the words
  (`STATUS_LINE_SAYS_EACH_ONCE.busy_day_said`).
- `wake_said`: where a hook wakes the session (the bare "Stop hook feedback" on the screen), the prompt hook shows the GM what came,
  `Woken: <the first thing its text asks>`, cut at 160 characters (GUESS), the rest counted. The session writes no
  line on whether the wake was needed. `make screen-turns` tells it by what the turn did: one that called no tool and told nothing past a word was not needed.
