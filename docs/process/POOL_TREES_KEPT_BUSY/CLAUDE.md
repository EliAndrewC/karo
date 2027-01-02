A free pool tree is not left idle while a task is ready: the lane's runner or the watchdog's wake fills it

- `queue_file`: no file lists the work, and no tool reads or writes a `queue.txt`: each open task reaches the ranking from its own line or
  file. What a task waits on is `waits-on` in its own file, where `make builder-done WAITS=` writes it on `staging`; a wait on the GM, a lane
  batch or the session is a hold (`make pool-hold ON=`).
- `ready_entry`: a task may be handed out where it waits on nothing and overlaps no task holding a tree. The overlap is read from its
  file's `touches` and `rule`, and a `[blocking]` or `[detection]` task's holds nothing.
- `overlap_by_crate`: two tasks overlap where both name one package, a Rust crate or what else `build.toml` marks, even in different files; any
  other path overlaps as written. A folder of packages named bare (`rust/gate`) is where a search ran and overlaps nothing.
- `overlap_by_decision`: two tasks overlap where the `rule` of each serves, changes or adds a rule of one decision, whatever code they name.
  A task with no rank is given no tree, a light one neither, while it overlaps, in any of these ways, a task of a feature ranked `first` that can
  start now or once work under way is in. A rank is an owed repair, `[detection]`, `[blocking]`, a label that weighs `next`, such a feature, or a
  `make prioritize` name the GM's words put there (`NAMED=`); what such a feature's task waits on goes on too. A run list keeps its own order.
- `overlap_by_change`: a task waits while a held tree has changed a file the task names by its whole path, or the card, history or `ident.json`
  of the decision its `rule` names, whatever the tree's own task says. Read at each ranking; a package changed elsewhere holds nothing.
- `paths_written_at_filing`: a filing with no `FILES=` has the paths its title and description name written as its `touches`, and its filer is told.
- `unread_wait_refused`: a task line's `(waits: ...)` clause in no form the tools read is refused by `make task-add`, which prints the
  forms and writes nothing, and by spec-lint; so is one naming only tasks mid-title with no quote mark before it. A wait that leads back to its own task, straight or through others, is refused by `make task-add`,
  `make builder-done`, its `WAITS=` too, and `make file-staged`. One that stands all the same (halves written apart, a hold on a feature, a stopped
  builder's report) the runner tells once. `make builder-done` and `make file-staged` refuse a task file written in a form the tools at work
  do not read, since its waits and holds would be lost: the code that reads a new form lands first, then the files.
- `day_held_at_filing`: a task that must wait for a day is filed with `NOT_BEFORE=<UTC time>`, which `make task-add` writes as its line's `(waits: <time>)`.
  A filing by hand whose title says `waits till`, `not before` or a coming date is asked for it; `NOT_BEFORE=no` where it waits for none.
- `need_held_at_filing`: a filing by hand whose title, description or details say it is built on, needs or comes after a task still open, which
  `WAITS=` does not hold, is refused with the task's id; so is one with a sentence that opens `Built on` or `Built after` and names no task, where it
  waits for none. `no` in `WAITS=` (`WAITS=no`, `WAITS="S118 no"`) says it can start before the rest. Any other mention is not asked.
- `next_named`: `make builder-next` and `make builder-done` name the pick and its brief command, and `make builder-next` first each task
  whose builder stopped in the tree it holds, and each task of the run list or the priority left out, with why.
- `idle_pick`: a free tree's pick stands where a builder's tree is free or may be made (one may while the trees are fewer than the count), its set's count, Rust or light, is
  unreached (at it, only for a pick that passes it) and a pick stands; no Stop is held over it.
- `decision_clears`: a pick held by a recorded decision (`waits-on`, `make pool-hold`, a kept `SCHED_OK` pass) is offered by no wake until
  the decision's time (`UNTIL=`, or the task line's `(waits: <time>)`) or conditions (`ON=`) are met. Every hold names one: `make
  pool-hold` and `make run-stop` refuse none, a filing is held on what holds it, a close-out's fix round for a day (a GUESS). `make
  builder-next` says once each hold lifted so. A lift names its tasks and is logged; only `make pool-hold CLEAR=1` with no `TASKS=` or `CATEGORY=` lifts
  every one, and a hold file that cannot be read is written over by nothing.
- `no_handout_passes`: where `make builder-tree` would refuse every pick, no pick is offered.
- `unfiled_commits_hold_no_tree`: a handout that starts from `develop` is not refused for the coordinator's commits `staging` lacks,
  nor waits while those it may file are filed.
- `pause_silences`: under `make pool-pause` no pick is offered and each filing is held until its end.
- `soft_cap_starts_nothing`: at the login's weekly soft cap the runner writes the pool's pause itself and briefs no new task; builders at
  work, their resumes, repairs, fix-ups and batches go on, and `make pool-start TASKS= GM=` starts the tasks the GM names and nothing else,
  until the pause ends. With no pause the same command puts them at the front of the queue in the order given, starts at once each that a free
  builder can take, and says of each which tree it is in or what it waits for. Under the GM's own pause it is refused; under
  the mode ONE BY ONE it works as under the cap's.
- `run_list`: under `make pool-run` only its tasks, in order (`BUILDER_SCHEDULING_POLICY.rank_order`), and any owed lane repair are picks. A filing is held until its end, a close-out's fix round
  too, since its own brief takes it; the session's other tooling or bug filings and `FOLLOW`'s joins go onto the list.
  Each change of the priority's names first logs the list before it; every change of a pool list holds one lock from its read to its write;
  and a task said to be put first is read back, refused where the list lacks it. It never stands beside `make designate`.
- `designated_only`: while `make designate` stands, the only picks are the work it names (tasks, whole features), what that waits on or needs
  (`make task-add OF=`), every repair, each new showstopper, each new task whose label weighs `next` (a bug of the status line), each new bug
  while its severity is critical (`major` too at the setting `designated-bugs`) and the follow-ups of these. No other work is held, only passed over; its
  stopped builder is not started again, and its tree keeps no member waiting. `LAST=` waits for the rest; the week's usage reset or `CLEAR=1` ends it.
  A task under way as its work is taken off finishes, started again where it stops short, until `DROP=` names it once more.
- `mode_of_work_said`: the mode of work is one of three, read from what decides the picks and kept in no record: BACKLOG (the whole queue by its
  order), DESIGNATED (under `make designate` or a run list) and ONE BY ONE (only tasks the GM names, by `make pool-start`), which the soft cap's
  pause makes by itself. `make work-mode` prints it with what the session may do in it; `SET=` with the GM's words sets what it is read from, moves no
  cap and neither lifts nor replaces a pause or a category on hold, and no pause ends it. The main session is told it at each start, after each summary, and at the first prompt after it changes.
- `designated_for_a_goal`: `make designate GOAL=` prints every open task whose type, title or token line serves the goal, with whether it can
  start. Each is taken (`ADD=`) or left with a reason (`LEAVE=`), and what is neither stays in the listing, by name. One filed later is named to the
  session once.
  Below the soft cap the session and its helpers add a follow-up or a fix of this kind without asking the GM; above it he names each task.
- `wishes_outside_said`: while `make designate` stands, each open task that came of the GM's words and has stood two days (a GUESS), neither designated,
  held nor in a tree, is named to the session once, with their words where it quotes them, to be taken, held with why it waits, or withdrawn; under a pause, once that
  ends. `make designate` lists them, and the daily review's page gives their count.
- `out_of_work_checked`: when no builder is at work, nothing queued can start and promotion is empty, the session itself is woken once, and again
  only after a builder has worked since; and once when some places stand empty with nothing to start, again only after the work ran out whole and all were filled. The line names
  `docs/process/question-lists/out-of-work.md`: each goal the GM set, kept in their words by `make goals`, is held against what was done, and
  `make goals ANSWER=` writes down what was found. It says so whoever starts the builders (`run-dispatch`), and nothing under a pause or a wind-down.
- `designated_short_said`: where fewer designated tasks can start than there are builders, the session is woken once a set of names, with the
  tasks that serve the goal and are not taken. Where the check of the goals (`out_of_work_checked`) is owed, it waits for the answer and ends with it;
  else it goes at once. A task done, or come in by itself, makes no new set.
- `refused_task_carried`: a run list set over another takes onto its end each open task whose brief the runner was refused under the old
  one, and says so; set again without the task, it drops it.
- `dry_list_said`: a run list with fewer tasks the runner can start than free trees wakes the session once, with the count the GM's
  hold keeps back; it waits for the check of the goals as `designated_short_said` does; under `make designate`, `designated_short_said` says it.
- `too_early_held_off`: a task whose builder stopped before building is passed over until the time or landings its report names (each on
  `develop`), or 4 hours (a GUESS) where it names none, or until its own line or file changes (a note folded into it aside), a later builder of it is briefed or
  `make pool-hold CLEAR=1` lifts it; a lane repair only for an estimate. A hold for a word of the GM's (the report's reason or the title says so) ends with none of the time, landing, bound or
  text change: only with a line starting `MAY START` in the task's file, a later brief or the lift. `make prioritize` lifts none and says each it leaves standing. So is built work whose report says
  `NOT met` and names one. One cut short is not held: stopped at its context cap, or with a handoff and work outside `specs/` and no time named, it is
  briefed again at once where no landing or GM's word is named; a tree with work in it stays, and is briefed there first once the hold ends. A tree with nothing changed in it is freed by the
  runner as the task is held off, whatever the report says or asks. One whose report asks the session for a guard suite's estimate, a lane repair's too, is held till its lines stand in its tree, which it keeps.
- `answered_taken_up`: a stopped builder's task whose question, or refused hand-in, the session answered in a handoff of the task is briefed
  again in its tree, once the answer has stood 5 minutes (a GUESS) and no hold or named wait stands. An answered refusal is no failed try.
- `oversized_set_aside`: a task whose own brief the sizing rule refuses is no pick, so the next one is briefed; a listed one is said once
  a list, with what mends it, and a designated one once a designation, waking the session. One refused as built
  already is no pick either, and is said the same way, a listed one waking too.
- `parked_batch_still_dispatches`: at `run-dispatch` = `runner` a batch whose step fails is parked and the runner lives on, until `make
  lane-start` or a move of the coordinator's `HEAD` or `staging` takes it up.
- `repair_one_dispatcher`: one lane repair is briefed by one path, the one that filed it or the runner's sweep, each holding the
  repair's lock from before its brief to after its log line.
- `runner_dispatches`: at `run-dispatch` = `runner` promotion's runner (validation's where hand-ins skip `staging`) briefs, while memory
  has room and several at once, promotion's red repairs, stopped tasks (looked for at each pick; one whose brief's runner was killed waits out
  no grace, one whose second brief was refused is tried again while its tree is held), then the run list, else the ranking, kept from pass to pass and made ahead of
  the place that takes it (S3377); what a hand-in closes, files or edits is taken off or ranked into it (S3403), and what a pick reads beside it is kept while its files stand(S3439), a moved branch having what moved alone read again (S3496) and a moved standalone task ranked in from its own file (S3523), the lines added to the logs alone sorted (S3538), no page that stood still read again (S3558) and git asked of what moved alone (S3579). A tree that comes free is picked for at once, before a pass's notices. Apart from the picks, once
  a minute, it says the landing and starts a session in each free research place, unfiled work first, then a reply to an issue. A brief refused for its task alone (closed, or refused whatever the time) stops no other start; any other refusal ends the pass.
- `two_projects_one_scheduler`: where `other` of `.settings/project/projects.toml` names a project, the factory's runner starts the builders
  of both: a free place goes to the one with fewer at work, the factory at a tie, or to the other where that one has nothing ready. The
  builder count, the light count, the account and a key's budget are one for both, and a pause of the factory's pool holds both. Each project's
  promotion is its own, its repairs too: while the factory's runner is stopped or wound down, the other's runner starts its own builders.
- `named_started_together`: `make builders-start TASKS= REASON=` starts builders on the tasks the session names, the runner's own way, with no
  gap between two starts and as many under way as memory has room for; one refused is said and stops no other. The runner then ends and resumes them.
  Each line of the pool's log is written whole, in one call.
- `empty_place_logged`: a pass that leaves a Rust builder's place empty writes a `run-places` line on the lane's log, how many and why (no
  task to start, no tree, no memory, the refusal, a pause, a wind-down, or freed since the pass's last pick: "no task can start" is said
  only of a place that pick found open), with each task that overlaps one at work, that task and the path, and how many
  tasks stood on each cause, one ready and not picked apart from one whose start was refused; once each time any of these changes;
  it wakes no one.
- `research_claimed`: every `make page-session` names its tasks in `TASKS=`, claimed for its tree, or `none: <reason>`; one a tree at work
  or with unfiled work has is refused. A `resume:` alone may name none and stands by its tree's claims.
- `wake_elsewhere`: a free tree's pick wakes the session by the watchdog alone, `COORDINATOR_KEPT_AWAKE`'s.

**Escape**: none - no turn is held. Instead: brief the pick, or record a decision of `decision_clears` or `pause_silences`;
`make watchdog-stop REASON=` where the session is rightly idle.

Owners: builder count `MEASURED_MAX_BUILDERS`; a pause's reach into the Stop's lane rules `COORDINATOR_KEPT_AWAKE.pause_holds_wake`;
builders on an API key `BUILDER_ACCOUNT_BY_KNOB.soft_cap_not_for_keys`; ranking, `SCHED_OK`, a priority's reach past the ranking
`BUILDER_SCHEDULING_POLICY`; lane hold `LANE_HOLD_RELEASED`; the runner's ending of an agent `LANE_AGENT_ENDED_BY_RUNNER`; the Stop's lane
wait, stall and the watchdog `COORDINATOR_KEPT_AWAKE`; the handover note of a Stop `COORDINATOR_HANDOVER_NOTE`.
