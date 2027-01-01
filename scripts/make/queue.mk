# The builder queue and pool: order, holds, pauses, the next builder.

# THE TOOLING NAMES THE BUILDERS' NEXT TASK (451 T313, T395, T297; the GM, 2026-11-26: "what
# you are doing sounds like something that we want our tooling to actually enforce. Because otherwise you just have to remember to
# keep our tasks in flight"), ranked from the open tasks themselves; no file lists them (S1872). The ranking and the overlap rule: rust/guard/shared/queue/src/builder_queue.rs; the commands: rust/gate/crates/task_brief/src/builder_queue.rs;
# the Stop refusal over them: rust/guard/builders/src/guards/pool_idle_hooks.rs. What a task waits on is in its
# own file (waits-on), any other wait is a hold (make pool-hold).
.PHONY: queue builder-next
# PROCESS: `POOL_TREES_KEPT_BUSY.next_named`
queue:          ## [project] the builders' queue: every piece of work the scheduling policy would hand out now, in its order, each with why it stands there, then each task that holds what the GM called out in the last 7 days and stands behind other work (S2287), then the pick make builder-next names (feature 451 T313, S1872)   [F=<feature>, preferred]
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" queue "$(or $(F),$(SPECIFY_FEATURE))"
# PROCESS: `POOL_TREES_KEPT_BUSY.decision_clears`
pool-hold: export POOL_HOLD_TASKS = $(TASKS)
pool-hold: export POOL_HOLD_GIVEN = $(origin TASKS)
pool-hold: export POOL_HOLD_REASON = $(REASON)
pool-hold: export POOL_HOLD_CLEAR = $(CLEAR)
pool-hold: export POOL_HOLD_UNTIL = $(UNTIL)
pool-hold: export POOL_HOLD_ON = $(ON)
# ESCAPE RECORDED ELSEWHERE: MAIN_OK as hold
pool-hold: export POOL_HOLD_MAIN_OK = $(MAIN_OK)
pool-hold: export POOL_HOLD_FILINGS = $(FILINGS)
pool-hold: export POOL_HOLD_CATEGORY = $(CATEGORY)
pool-hold: export POOL_HOLD_CATEGORY_GIVEN = $(origin CATEGORY)
pool-hold: export POOL_HOLD_RUNNING = $(RUNNING)
pool-hold:      ## [project] HOLD PICKS FOR THE GM'S GO, recorded once (pool-hold.json in the git common directory): the scheduling policy passes each held task over - make builder-next, the pool-idle Stop - said as passed with its reason, until CLEAR=1 lifts it (the named tasks, or every one) or a builder's tree is taken for it (its go given); a lane repair is held by its id, TASKS=r<n>, which also frees the memory and count room kept for it (468 T163); each pick a Stop's SCHED_OK line names is kept here too, until the pick changes (468 T163); bare, it lists the hold (feature 468 T130); FILINGS=on holds each task make task-add files as it is filed while handouts run - the pause's filing rule without the pause, so no mid-run filing blocks a Stop - until FILINGS=off (468 T146); every hold names its end, one refused with neither a hold that waits for the GM is recorded ON=GM:Q<n> or ON=GM (a reason that says so is refused without one) and no program lifts it or puts its task first (S3728); UNTIL= nor ON= (527 T63): UNTIL= holds the tasks until that UTC time, when the hold lifts itself (501 T51), and 3 days or more away moves a task out of a feature that has other work (S3456); ON= lifts it once each condition is met - the GM's question answered, the shared tools built, the feature closed, the run list, the pause or FILINGS=on over; session ends by CLEAR=1 alone; lane:<batch|repair>, which waits on main, is refused without MAIN_OK="<why main>", kept with the hold's reason (S3071); make builder-next says each hold lifted so - and a feature named with no task, TASKS="384", is held whole (498 T08)   TASKS="<F> T<n> [T<n> ...] [<F> T<n> ...]" REASON="<why it waits, two words or more>" UNTIL=2026-12-25T00:00Z | ON="GM:<f>#<row> tools:<commit> F<n> run pause filings session" | CLEAR=1 [TASKS=...] | FILINGS=on REASON="<why>" | FILINGS=off | CATEGORY="type:<type> /<domain> F<n>" REASON="<why>" [RUNNING=goes-on] | CLEAR=1 CATEGORY=... (every open task of a type, a domain or a feature, one filed later too; a builder at work hands in and is not started again, RUNNING=goes-on starts it again, S1565)
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" pool-hold
# PROCESS: BUILDER_SCHEDULING_POLICY.category_held
.PHONY: open-tasks
open-tasks:     ## [project] the open tasks counted, and a line for each category of them on hold (research while make research-deferred stands, the map's while map-work is off, those of make pool-hold CATEGORY=): how many wait, why, what lifts it, what is at work (S1565)
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" open-tasks
# PROCESS: BUILDER_SCHEDULING_POLICY.policy_record
.PHONY: labels
# PROCESS: BUILDER_SCHEDULING_POLICY.label_weighted
labels: export LABELS_LABEL = $(LABEL)
labels: export LABELS_WEIGHT = $(WEIGHT)
labels: export LABELS_BUGS = $(BUGS)
labels: export LABELS_NAMES = $(NAMES)
labels: export LABELS_FILES = $(FILES)
labels: export LABELS_WORDS = $(WORDS)
labels: export LABELS_SWEEP = $(SWEEP)
labels: export LABELS_T = $(T)
labels: export LABELS_CARRY = $(CARRY)
labels:         ## [project] THE LABELS OF TASKS AND THEIR WEIGHTS, by which the GM sets how early a kind of work comes with no task and no build (S3177): bare, each label with its weights, whose words set them and how it is found; LABEL= with a weight shows the first 15 of the queue as it stands and as it would be, and sets it only with WORDS=, held at the next pick; LABEL= with NAMES= or FILES= adds a label or changes how it is found; SWEEP= gives the open tasks with no labels field theirs   [LABEL=<label> WEIGHT=<n>|next WORDS="<the GM's words, dated>"]
##  LABEL=<label>    small letters, digits and `-`, as ttt-report
##  WEIGHT=<weight>  what a task's number is multiplied by, 0 to 1000, 1 for no change; or next, right behind [blocking] work
##  BUGS=<weight>    the same for its [bugfix] tasks alone, in place of WEIGHT
##  WORDS=<text>     the GM's words, dated: with none a weight is shown and not set
##  NAMES=<words>    what a title says in its opening clause where it is about the label, apart by commas
##  FILES=<paths>    the files, and folders ending in /, that serve it alone, apart by commas
##  SWEEP=1|write    list the open tasks whose labels are worked out and those no program can settle; write puts the first sort's in their files
##  T=<tasks>        S12 F498.T06, to carry CARRY=<labels, or none>, written in their files
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" labels
.PHONY: feature-rank
feature-rank: export FEATURE_RANK_F = $(F)
feature-rank: export FEATURE_RANK_FORM = $(FORM)
feature-rank: export FEATURE_RANK_WORDS = $(WORDS)
feature-rank: export FEATURE_RANK_CLEAR = $(CLEAR)
feature-rank:   ## [project] WHICH FEATURE RANKS OVER THE OTHERS, kept in pool-features.txt of the git common directory and never committed: first (its every task after what blocks everything), all, floor <n> or share, on the GM's words, which its request.md keeps; CLEAR=1 takes it away; bare, it lists them (feature 498 T08)   F=<feature> FORM="first|all|floor <n>|share" WORDS="<the GM's words, dated>" | F=<feature> CLEAR=1
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" feature-rank
# PROCESS: `POOL_TREES_KEPT_BUSY.pause_silences`
pool-pause: export POOL_PAUSE_REASON = $(REASON)
pool-pause: export POOL_PAUSE_SOFT_CAP = $(SOFT_CAP)
pool-pause:     ## [project] PAUSE THE POOL while the GM has stopped the run (pool-hold.json's paused field): the pool-idle Stop says nothing, and each task make task-add files is held as it is filed (make pool-hold's hold, its reason "filed under the pool's pause"), so no filing blocks a Stop; make pool-resume ends it (feature 468 T140); SOFT_CAP=1 is the weekly soft cap's pause, its account, 7-day figure, cap and week's reset read from this session's usage reading and recorded, so it lifts itself once that account's cap is raised above the figure or its week resets (477 T401)   REASON="<why the run is stopped, two words or more>" | SOFT_CAP=1 [REASON=]
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" pool-pause
# PROCESS: `POOL_TREES_KEPT_BUSY.pause_silences`
pool-resume:    ## [project] END THE POOL'S PAUSE (make pool-pause) and any run list (make pool-run): the pool-idle Stop judges again by the scheduling policy; the tasks filed under either go back to the ranking, named (527 T63) (feature 468 T140, 477 T344)
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" pool-resume
# PROCESS: `POOL_TREES_KEPT_BUSY.soft_cap_starts_nothing`
.PHONY: pool-start
pool-start: export POOL_START_TASKS = $(TASKS)
pool-start: export POOL_START_GM = $(GM)
pool-start: export POOL_START_CLEAR = $(CLEAR)
pool-start:     ## [project] START THE TASKS THE GM NAMES, NOW. With no pause (S3411) they go to the front of the queue in the order given, each that a free builder can take is started at once, and the last lines say of each which tree it is in or what it waits for. While the weekly soft cap's pause stands they start and nothing else does (S3088): the lane's runner takes them as it takes a repair, the pause standing for all else; each one's hold is lifted, and it joins the designated work or the run list where one stands; what a named task waits on is said, not started; they end with the pause, CLEAR=1 takes them off, and bare it lists each with whether it can start; refused under the GM's own pause   TASKS="<F> T<n> [T<n> ...] S<n>" GM="<his words>" | CLEAR=1
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" pool-start
# PROCESS: `POOL_TREES_KEPT_BUSY.run_list`
# PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
# PROCESS: BUILDER_SCHEDULING_POLICY.follow_by_kind
pool-run: export POOL_RUN_TASKS = $(TASKS)
pool-run: export POOL_RUN_REASON = $(REASON)
pool-run: export POOL_RUN_CLEAR = $(CLEAR)
pool-run: export POOL_RUN_FOLLOW = $(FOLLOW)
pool-run:       ## [project] THE POOL'S RUN LIST (pool-hold.json's run field): make builder-next and the pool-idle Stop offer only the tasks named, in the order given (memory, overlap and owed-repair checks as ever; a listed task's own lane repairs with them), a task ticked or handed in skipped; each task filed meanwhile held as under make pool-pause but the session's own tooling or bug filing (KIND=<kind>/tooling, KIND=local/<domain>), which joins its end (477 T464); once every one is done nothing else is handed out, said, until a new list, CLEAR=1 or make pool-resume; setting it lifts a pause and the listed tasks' holds; FOLLOW=1 lets a listed task's follow-ups (filed from its builder's tree) join its end, a task's own :<n> or make tiers' run-follow-depth levels, at most run-follow-cap joined, the next one held and the run going on; at make tiers' run-dispatch=runner a list set starts the lane's runner where none lives, which takes its tasks (477 T420); bare, it lists the run; set or listed, it names each listed task passed over above the pick with why, the held tree and the path it overlaps at (494 T67) (feature 477 T344)   TASKS="<F> T<n>[:<depth>] [T<n> ...] [<F> T<n> ...]" [FOLLOW=1] [REASON="<why>"] | CLEAR=1
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" pool-run
# PROCESS: `POOL_TREES_KEPT_BUSY.designated_only`
designate: export DESIGNATE_WORK = $(WORK)
designate: export DESIGNATE_ADD = $(ADD)
designate: export DESIGNATE_DROP = $(DROP)
designate: export DESIGNATE_LAST = $(LAST)
designate: export DESIGNATE_GM = $(GM)
designate: export DESIGNATE_CLEAR = $(CLEAR)
designate: export DESIGNATE_GOAL = $(GOAL)
designate: export DESIGNATE_LEAVE = $(LEAVE)
designate:      ## [project] ONLY THE DESIGNATED WORK IS HANDED OUT, while usage is short (531): the tasks and whole features named, what they wait on, every repair, every new [blocking] filing and the follow-ups of these; everything else is passed over, no hold written. LAST= names work for the end, ADD= and DROP= change the set (a task under way finishes; DROP= of it once more takes it off), GOAL="token savings" prints every open task whose type, title or token line serves it, with whether it can start, to take (ADD=) or leave with why (LEAVE="S1 S2: <why>; S3: <why>"), a later one named to the session once, GOAL=none ends it, GM="<his words>" lifts the hold of each task named by itself, CLEAR=1 ends it, and the week's usage reset does; no argument lists it, each member with why. Lifts no pause; refused beside a run list (make pool-run)   [WORK="530 503 S2117"] [ADD=] [LAST=] [DROP=] [GOAL=] [LEAVE=] [GM=] [CLEAR=1]
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" designate
# PROCESS: `POOL_TREES_KEPT_BUSY.out_of_work_checked`
goals: export GOALS_GOAL = $(GOAL)
goals: export GOALS_BY = $(BY)
goals: export GOALS_SEEN = $(SEEN)
goals: export GOALS_DROP = $(DROP)
goals: export GOALS_ANSWER = $(ANSWER)
goals:          ## [project] THE GM'S GOALS, in their own words, each with what serves it and how one sees that it is reached, kept outside git until reached or withdrawn; no argument prints of each its open tasks by what keeps them, and what those wait on to the end. The check when the work runs out goes by docs/process/question-lists/out-of-work.md; ANSWER= writes it down, and lets the notice that work runs short go to the GM   [GOAL="<words>" SEEN="<how>" [BY="532 S2117"]] [DROP=<n>] [ANSWER="1: reached, <what was seen>; 2: open, <what it needs>"]
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" goals
# PROCESS: `POOL_TREES_KEPT_BUSY.mode_of_work_said`
.PHONY: work-mode
work-mode: export WORK_MODE_SET = $(SET)
work-mode: export WORK_MODE_WORK = $(WORK)
work-mode: export WORK_MODE_GM = $(GM)
work-mode:      ## [project] THE MODE OF WORK, and what the main session may do in it, as it is told at each start, after each summary and when it changes (S3441): BACKLOG, the whole queue by its order; DESIGNATED, only the named work, to which the session adds follow-ups and fixes itself; ONE BY ONE, only the tasks the GM names, each by make pool-start. It is read from make designate, make pool-run and the pool's pause, and SET= sets those: BACKLOG ends the designation and the run list, DESIGNATED designates WORK= (none: what is designated stands), ONE BY ONE lets nothing start but what the GM names until another mode is set. The weekly soft cap makes it ONE BY ONE by itself, and a mode set meanwhile comes after it; no cap, no category on hold and no make pool-pause is moved   [SET="BACKLOG | DESIGNATED | ONE BY ONE" GM="<their words>" [WORK="530 S2117"]]
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" work-mode
prioritize: export PRIORITIZE_T = $(T)
prioritize: export PRIORITIZE_F = $(or $(F),$(SPECIFY_FEATURE))
prioritize: export PRIORITIZE_CLEAR = $(CLEAR)
prioritize: export PRIORITIZE_NAMED = $(NAMED)
prioritize:     ## [project] A PRIORITY THE TOOLS CARRY: the task put on the list with what it waits on ahead of it, the list in this order: the GM's own names (marked by NAMED=, filed PRIORITY=first, or quoting him), the last put first; the tasks that take a refused step out; the rest by their number, as make queue shows it (S3186). A wait is its line's (waits: ...), after T<n> and once T<n> lands (another feature's as <F> T<n>), its file's waits-on, an open line that lands before it, each with its own waits ahead, a wait with no open box said - and its open follow-ups (<task>'s follow-up) go on it too; under a run list (make pool-run) the prioritized names at its head, the rest in order, its follow-ups filed under FOLLOW=1 joining them and make pool-run TASKS= keeping it at the head; with none, the scheduling policy ranks it first after an owed repair, [blocking] work and the status line's bugs, nothing passed over, until CLEAR=1 (feature 477 T436); the list's first 8 names that no hold keeps go first at every other wait too: their trees start at staging's tip, waiting for no promotion of their filing, and their builds take the next compiler place (511 T22); NAMED= marks a task the GM called a priority in words, moving nothing: make watchdog says it once it has neither landed nor moved for an hour, on the list or off it, held or not (511 T21); a pool-hold hold is lifted only where the GM named the task (NAMED=, PRIORITY=first, pool-start), and one that waits for the GM never (S3728); each change of the list first writes the list before it to builder-pool.log, a line of the event priority (S1188)   T=<task> F=<feature> [NAMED="<the GM's words>" | CLEAR=1, its mark off and its name off the list] | CLEAR=1
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" prioritize
# PROCESS: `POOL_TREES_KEPT_BUSY.next_named`
# PROCESS: BUILDER_SCHEDULING_POLICY.one_ranking
builder-next:   ## [project] the next task to hand a pool tree, the scheduling policy's pick (.settings/builder-policy.toml, 461 T82: its classes, then each feature's form, over every lane repair and open task) among those whose crates and files overlap no task holding a tree (a shared crate or path, or one under the other by whole path components), with its exact make builder-brief command, each run list task passed over above the pick and why (494 T67), and the pool's count against the builder count (the recorded one, make builders-set, else 4, builder_queue::BUILDERS); with none, why - what make builder-done prints as its first step and the pool-idle Stop guard refuses a turn's end over (feature 451 T313, T297)   [F=<feature>]
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" builder-next "$(or $(F),$(SPECIFY_FEATURE))"
lane:           ## [project] the landing lane as it stands, computed from the pool's log, the done refs, origin/main and the lane's log (karo-lane/lane.jsonl in the git common directory): each hand-in on the lane with its state (waiting, in batch, ejected -> repair), each open batch with its state, the last landed batch and the repairs open; reads only, no fetch (feature 461 T11); and, where they differ, the commit the running runner was built from beside origin/main's - a runner whose tree's tool moved starts again on that build before its next batch (461 T153)
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" lane status
