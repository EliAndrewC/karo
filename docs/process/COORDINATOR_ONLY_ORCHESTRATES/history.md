## A new part of the notes is filed with its index line (2026-12-24, 499 T82's repair r711)

- **Weighed**: a kept file newly opened under `docs/` left for `FILES` to name, or taken by the filing; an arbiter's ruling
  filed with every kept file standing changed, or its row alone.
- **Rejected**: leaving the new file: a filing took the notes' index line without its new part, and the dead link turned a
  promotion red. The ruling's wide filing: that was the filing, run while the session was still writing the note.
- **Taken**: the new file under `docs/` is taken, `filings_own_files` (why.md), and a ruling commits its row alone.
- **Reopens**: a new kept file under `specs/` left behind that a filed page links, or an agent's draft under `docs/` taken.
- **Measurements**: none; the one red, correctness batch check-3863, 2026-12-24.

## A filed task's box and stub: left for the next filing, or sent at once (2026-12-15, 477 T542)

- **Weighed**: `make task-add` leaving its writes uncommitted for a later `make file-staged`, or committing and filing them itself.
- **Rejected**: leaving them: about four hand merges on 2026-12-14, each under `CARRY_HERE_OK` or `COORDINATOR_EDIT_OK`, of a stub
  that landed beside its builder's filled section (477 T542).
- **Taken**: filed at once, `task_filed_at_once` (why.md); a paperwork dispatch's tree joined with 477 T656.
- **Reopens**: a stub found on `staging` beside its task's filled section.

## A paperwork dispatch's filings: the coordinator's tree, or one of its own (2026-12-16, 477 T656)

- **Weighed**: agents that draft and file working in the coordinator's tree, or each in a light worktree made for its dispatch.
- **Rejected**: the coordinator's tree: the session kept out while they committed, so its own filings waited, and on 2026-12-16 a
  git lock collision and a tree move lost commits (477 T656's line).
- **Taken**: a tree of its own, from which `make file-staged` files as from the coordinator's, `filings_own_files` (why.md).
- **Reopens**: the session's filings waiting on such an agent again. Set here, no source giving a trigger.

## The session's long calls: remembered, refused, or moved out of its turn (2026-12-21, 501 T30)

- **Weighed**: the session choosing each `timeout` with care, a refusal of a long one, or the call rewritten.
- **Rejected**: care: a `make file-staged` held the turn 7 min 45 s under a 500 s `timeout`, and the GM asked that tooling, not the
  session's memory, see to it (`specs/501-lane-builder-followups-8/request.md`).
- **Rejected**: a refusal: it costs a turn for a call the guard can rebuild.
- **Taken**: the rewrite, `long_calls_leave_turn` (why.md). In the session's transcript of 2026-12-18 to 12-21, 1,456 of 3,978
  foreground calls ran past 5 s and held the turn 962.3 minutes beyond it; 23 were moved by their `timeout` and none was killed.
- **Weighed**: a cap of 15 s, the task line's, or of 5 s.
- **Taken**: 5 s, the GM's figure; the 15 s was the session's own guess (501 T30's plan section).
- **Reopens**: a moved call killed, or its work run a second time (`docs/process/audits/coordinator-foreground-cap.md`).

## Ending a session it started: the GM's leave, or its own judgment (2026-12-24, RN-263)

- **Weighed**: asking the GM before it ends another Claude session, or ending one it started on its own judgment.
- **Rejected**: asking: no rule of the project had asked it, and a duplicate session started by mistake held compile places for 23
  minutes meanwhile.
- **Taken**: its own judgment, `ends_own_sessions` (why.md), by the GM's ruling
  (`specs/526-lane-builder-followups-16/request.md`). Answers RN-263 with `ends_own_sessions`.
- **Reopens**: a session ended that it had not started, or work lost with one it had.

## Three rules placed here, one beside (2026-12-25, 528 T54)

- **Weighed**: which decision owns each rule above, none of which any card stated: this one, or for the filed task
  `FILING_REPLAYED_NEVER_MERGED`, for the long calls `COORDINATOR_KEPT_AWAKE`, for the ended session `CONTAINER_KILL_REFUSED`.
- **Rejected**: `FILING_REPLAYED_NEVER_MERGED`: it says how commits are laid on `staging`, whenever they are sent.
- **Rejected**: `COORDINATOR_KEPT_AWAKE`: it says what must wake the session, and would stand unchanged were no call ever moved.
- **Rejected**: `CONTAINER_KILL_REFUSED`: it says which signals nobody may send, not whose sessions the coordinator may end.
- **Taken**: this ident, weighed together with what it holds: what the session files, and that its turn is for the GM and for
  handing out work. That a document agent works in a tree of its own went to `WHO_MAY_WRITE_WHERE.paperwork_own_tree`, whose
  subject is each writer's place.
- **Reopens**: any of the three claimed by a narrower ident.

## A hunt or a mend past 8 commands is handed over (2026-12-25, S1780)

- **Weighed**: what to take away once the GM found the session too chatty and asked whether it runs too much itself: its wakes, by holding the
  watchdog's lines back, or its own work by hand.
- **Rejected**: rounds of 30 minutes for the watchdog. The GM: "If there is genuinely something valid that the watchdog lets you know
  about, then it's bad to wait!"
- **Rejected**: a rule for the session to remember. The GM: "we want process based enforced fixes for all of this".
- **Taken**: `hunt_handed_over`, a refusal that prints the hand-over, and
  `busy_day_filed`, a day's task that asks first whether its number is wrong, since the GM said not to
  presume it (`docs/process/COORDINATOR_ONLY_ORCHESTRATES/measurements/2026-12-25/standalone-s1780-by-hand/results.md`).
- **Reopens**: looked at on 2027-01-08 (`rows.py`; `make guard-log GUARD=wake-calls`): 30 rows past 8 a day now, and it comes out at 30
  or more then, or with `BY_HAND_OK` on more than one refusal in four.

## The line a day of wakes is held to (2026-12-26, S1844)

- **Weighed**: 12 an hour kept, or the 4 put to the GM on 2026-12-25, with the wakes that bring them news left out of the count.
- **Rejected**: 12: the hours they complained of late that evening ran at 13 (`make session-turns`).
- **Taken**: `busy_day_filed`, as it now stands.
- **Reopens**: the GM names another number.

## A standalone task's file: kept as a feature's task file, or a builder's (2026-12-26, S1858)

- **Weighed**: keeping `specs/open/standalone-tasks/S<n>.md`, its closed twin and the queue beside them as a feature's
  `tasks/F<nnn>.T<n>.md` and `queue.txt` are, or leaving them to `other_writes`.
- **Taken**: kept, `other_writes` and `filings_own_files` (why.md).
- **Rejected**: leaving them out: both kinds of file hold a task's box and its plan section. The list named the features' folders alone, and
  no source gives a reason.
- **Reopens**: a new home for task files left off the list.

## The queue file no longer the session's (2026-12-26, S1872)

- **Weighed**: a `queue.txt` left among the kept files, against `other_writes` holding it as any other file.
- **Rejected**: left there: nothing reads the file since S1872, so an edit of it would change nothing and say it had.
- **Taken**: `other_writes` holds it; a wait the session decides goes in `make pool-hold`.
- **Reopens**: a file of the pool's that the session must write by hand.

## `make owe` no longer started in the background (2026-12-26, S1544)

- **Weighed**: a further attempt after 526 T20, S1532, not enough because a plain bug in the first, which ended `make owe`'s wait to
  spare the session a wake and left it among the `SLOW` targets, and other: the second covered filings alone. `owe` kept there, or dropped.
- **Rejected**: kept: it waits on nothing since 526 T20, and started in the background its end wakes the session.
- **Taken**: `long_calls_leave_turn` as it stands, `owe` a call like any other: in the foreground, up to the cap.
- **Reopens**: `make owe` calls that often run past the cap.

## How long the GM's messages wait (2026-12-29, S1634; the GM, RN-081)

- **Weighed**: a further attempt after 501 T30, not enough because other: it counts the minutes a call holds the turn, from which no message's wait
  can be read. The wait till the session takes a message up, or till it answers.
- **Taken**: till it leaves the queue, which `long_calls_leave_turn` hastens: `make session-turns` prints the day's median and longest, from the
  transcript's queue lines. One the GM took back stood queued till then, and counts so. Answers RN-081 with `long_calls_leave_turn`.
- **Rejected**: till the answer: it holds the work the message asked for, and the GM asked how long messages "stay queued and not delivered".
- **Measurements**: `make session-turns`, 2026-12-29: 407 waits from 2026-12-17, a day's median 3.7 to 11.8 s, the longest 401.4 s (2026-12-21) and
  none past 32 s since 2026-12-24. By hand on 2026-12-05: 18 messages, median 20.0 s, longest 71.1 s.
- **Reopens**: a day's median past 9 s two days running, since the GM asked for "a single-digit number of seconds" (2026-12-05).

## A day past its line is filed first and on the GM's list, and not beside the look's own task for the turns (2026-12-31, S3337, `busy_day_filed`)

- **Weighed**: a further attempt after S1864, the task this rule filed on 2026-12-25, not enough because nothing enforced the rule: it stood for six
  days with no builder. **The cause**: it was filed at no place in the queue, off the GM's list.
- **Taken**: its filing goes first and is listed, and none is made while the four-hourly look has a task open for the session's turns.
- **Rejected**: the rule taken out for the look's figure: the look counts no commands an hour.
- **Reopens**: a second such task open a week with no builder.

## A call moved to the background is waited for a little, till anyone writes (2026-12-31, S3405, `long_calls_leave_turn`)

- **Weighed**: a further attempt after 501 T30, S2442 and S2508, not enough because a case was left: 501 T30 took one more wake a moved call as its
  cost, and the others refuse the next job, not the turn that the moved one's end opens. **The cause**: the call leaves the turn at 5 s
  whether or not anyone waits, and the session, with nothing left to do, ends its turn on one about to end.
- **Taken**: the hook after the move waits up to 45 s for the end, and the first message to the session ends the wait. The cap is there so that the
  GM's question does not wait, and it still does not.
- **Rejected**: a longer cap: the GM's question would wait behind it.
- **Rejected**: the end told quietly at the next turn, as a filing's is: of the six such ends of 2026-12-31 after 19:00Z four were steps of a report
  the GM waited for, which would have stood still.
- **Rejected**: a Stop held while such a call runs: a refusal is a line on the GM's screen too, and four of the six had ended before the Stop was over.
- **Rejected**: a wait for calls sent to the background on purpose: the session answers the GM beside them.
- **Measurements**: `measurements/2026-12-31/s3405-moved-calls/results.md`.
- **Reopens**: a message to the session that waited on the hook, or ends past 45 s that open more turns than the 15 in four days they do now.

## `staging` is asked for what a command filed (2027-01-01, S3494, `task_filed_at_once`)

- **Weighed**: a first attempt at this trouble: `make task-add` said F536.T08 filed on 2026-12-31 because the filing had ended well, its directory held back.
- **Taken**: `clone_kept::lacks` asks `staging` for each file after the filing, for `make task-add`, a setting and a ruling alike.
- **Rejected**: a filing that holds something back ending red: it is the normal end while a spec is written, and each of its callers would stop on it.
- **Reopens**: a task said filed that `staging` lacks, or one said not filed that it has.

## The calls that held the session are in the guard log, and no wait is tied to its call (2027-01-01, S3623, `long_calls_leave_turn`)

- **Weighed**: a further attempt after S1634, not enough because a case was left: it prints how long the GM's messages waited and not "which calls held the session", which RN-081's
  reviewer was to say. **The cause**: the calls stand in another log, which the mark did not name.
- **Taken**: nothing new. `make guard-log GUARD=foreground` lists each call moved off the session's turn at 5 s or from its start, with its command. So no call of the shell's holds a message longer
  than that. Answers RN-081 with `long_calls_leave_turn`. Answers RN-069 with `hunt_handed_over`.
- **Rejected**: a column in `make session-turns` that names the call a message waited behind: the GM asked for waits of "a single-digit number of seconds", and the day's median has been 4.1 to 6.9 s
  since 2026-12-27, the longest 46.4 s. It would name calls that are cut short already.
- **Reopens**: as S1634's entry says; or a wait over a minute, whose call is then looked up by hand.

## A filing's pick beside a draft the filing holds back infers no rename (2027-01-01, S3365, `task_filed_at_once`)

- **Weighed**: a further attempt after S3494, not enough because a plain bug was left: `clone_kept::lacks` says a task is not on `staging`, but F537.T02
  to T08 were laid there at another path on 2026-12-31. **The cause**: the picked commit's parent held F537.T01, which `staging` never had, git paired it
  with `S3362.md` and took its folder for moved (`git merge-tree` of `2c9139ad320` onto `216dd0719c1`, 2027-01-01).
- **Taken**: `holds_never_landed` in `carry/pick.rs` turns `merge.renames` off for the filing's pick (`Lines::Kept`) where such a file stands, so a task
  filed beside a held one stays in its folder and is held with it.
- **Rejected**: `merge.directoryRenames=false` alone: git would still pair the held file with a like one and could lay an edit of it there.
- **Rejected**: renames off for every filing's pick: an edit of a task closed on `staging` would no longer follow it.
- **Measurements**: `measurements/2027-01-01/s3365-misplaced/results.md`.
- **Reopens**: a filed file on `staging` at a path its tree never had, or a filing stopped on an edit of a file `staging` moved.
