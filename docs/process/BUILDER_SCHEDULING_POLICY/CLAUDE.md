The next builder task is the scheduling policy's pick, and a brief or a start that departs from it states why

- `policy_record`: the classes are `.settings/builder-policy.toml`'s, the features' forms `make feature-rank`'s, outside git, a line
  the GM's dated words. With no class named, as now, the number orders by the file's `[points]`, a changed one at the next pick;
  malformed, read as the built-in points and said.
- `one_ranking`: every offer, brief, start and pick wake asks one ranking.
- `rank_order`: an owed repair or fix-up; `[detection]`; `[blocking]`; what a label weighs `next` (a bug of the status line); a `<key> first` feature; the
  number, the higher first (where the record names classes, those instead); the feature's form (floor unmet, `all`, `share`, floor met); the caller's feature; name order; queue
  lines by task number, then unlisted tasks. A `make prioritize` task comes next after an owed repair,
  `[blocking]` work and those bugs, the run list (`POOL_TREES_KEPT_BUSY.run_list`) after an owed repair, its `[blocking]` tasks
  and those bugs first where it holds a prioritized one. Those tasks stand in this order: the GM's own (marked by `NAMED=`, filed
  `PRIORITY=first`, or quoting him in title or description), the last put first; the removals of refused steps (`BUILDER_STEP_WEIGHED.refused_taken_out_next`); the rest by the number;
  what one waits on ahead of it. `make designate`'s work stands in this order, what `LAST=` names behind the rest.
- `closing_half_ahead`: a prioritized or run-list task whose build half is in goes ahead of the listed tasks not begun.
- `perf_by_benefit`: a task's number is the points of what it is - critical bug 400, measurement 350, a saving of time or tokens 300, other bug that happened 200,
  the rest 100, theoretical bug 0 - plus its `[benefit: ...]` in proportion, 20 for each percent of a week's spend (`%/week`),
  10 for each 100 min/day. No saving is cut off, and one not said keeps the 300. What the task costs is not counted. Of two alike the older goes first. By classes: the larger benefit first, one under 5 min/day after bugfix; `make task-add` tags a speed filing `[perf]` and asks it `[blocking]` or not, and a `local` task
  `[blocking]`, `[perf]` or neither. A bug is asked neither: its severity says it (`TASK_IS_ITS_OWN_FILE.severity_said`).
  Any filing, a bug's too, that names a cost in minutes, hours or tokens or a refused step of the builders, or is typed Speed-up or Token-efficiency,
  says what it will save: `BENEFIT=`, a refused step's own minutes standing in the line to run again, or `BENEFIT=no:"<why>"` where it saves nothing and has neither type;
  a size not known, `BENEFIT_OK="<why>"`. A program's filing gives what it knows, a refused step's row, or says that the size is unknown.
- `stopped_bugfix_blocking`: a `[bugfix]` line naming a stopped lane, runner or landing ranks `[blocking]`.
- `status_line_bug_next`: the label `status-line` starts with the weight `next` for its bugs, by the GM's words: a `[bugfix]` that carries it
  ranks right after `[blocking]` work. `make task-add` files a bug whose label weighs `next` as critical, whatever lesser severity was
  given, and says so. Filed or tagged while `make designate` stands, it is in that work.
- `label_weighted`: a task carries labels, each naming one thing it affects (`labels:` in its file; with no such field, worked out by its
  title's opening clause and the files it names), and `make labels LABEL= WEIGHT= WORDS=` sets a label's weight on the GM's words, held at
  the next pick with no task, build or commit. A weight multiplies the task's number, 1 where none is set, or is `next`; `BUGS=` weighs its bugs apart;
  of several labels the largest holds. What stops everyone and owed repairs stay ahead. With no `WORDS=` it shows what would move and sets
  nothing. `make task-add` asks `LABELS=` where a task names a label's thing in passing. The labels: `.settings/task-labels.toml`, then
  `task-labels.jsonl` of the git common directory.
- `departure_refused`: `make builder-brief` by hand refuses work below the pick, `make task-start` below the class pick, light
  work held to the first light work and Rust work to the first Rust work; a start of the task its own pool tree is held for passes. Each
  refusal names the pick's command and `make prioritize`, the one way to put a task ahead of the queue. `make builders-start` is not ranked: its
  `REASON=` is required and logged.
- `wait_never_passed`: `make builder-brief` refuses, before a tree is taken, a task whose line's `(waits: ...)` names a task of its
  feature still open and outside the brief, or a time still ahead; no escape passes it, `SCHED_OK` neither. A lane repair is not asked.
  So too a piece of an overhaul, `shape: Overhaul, rollout` in its file, before its feature's rollout, but for the one task that the
  `**Trial**:` line of the feature's `shape.md` names; the ranking passes the others over.
- `category_held`: every open task of a category on hold is passed over, one filed later too: the map's while `map-work` is off,
  research's (`RESEARCH_WAITS_ON_SWITCH.tasks_passed_over`, the map project's), and each `make pool-hold CATEGORY="type:<type> /<domain> F<n>" REASON=` names,
  lifted by `CLEAR=1 CATEGORY=`. A builder at work on one hands in and is not started again where it stops short, unless
  `RUNNING=goes-on`. A brief by hand takes one, the category standing.
- `pass_kept`: nothing records a pass now; one already kept passes its pick over to its end.
- `first_at_every_wait`: the first 8 names (a GUESS) of `make prioritize`'s list that no hold keeps wait for no promotion of their filing, and their long
  builds take the next compiler place, behind critical and short ones (`COMPILER_PLACES_SHARED`). A ninth keeps its place in the ranking
  alone.
- `priority_asked`: `make task-add` refuses a filing that does not say whether the GM's words call it a priority: `PRIORITY=first` heads
  the list, `last: <reason>` puts it on by its number whatever it quotes, `no` gives no place and is refused where title, description or details quote him saying so, or hold any words or
  named message of his of the last 7 days (a GUESS). `make queue` names such a task behind other work. No escape: answer `first`, or
  `last: <reason>` where he put it off or its kind is on hold. Of a task already filed: a Stop is held where the final message says that it goes first, or the GM asked for it by its
  id in the turn, and no list holds it; `make prioritize` answers, or `make stop-pass RULE=first WHY=`. A claim that names no task is held too, unless the list gained a name in the turn.
- `ruled_priority_given_unasked`: work that meets what was already ruled high priority (a class of the record, `[blocking]`) is
  given its tag when that is found, without the GM naming it: at filing, or on a standing task by `make task-tag`, which writes
  `[blocking]` and `[bugfix]` alone. Nothing refuses an untagged one, so there is no escape.
- `follow_by_kind`: under `make pool-run FOLLOW=1` a task's kind sets its follow depth and cap, `run-follow-depth` and
  `run-follow-cap` with no kind, its own `:<n>` over either.

**Escape**: `SCHED_OK="511 T40 past 511 T04: <why T04 cannot run now>"` on the brief or start: it names the task it starts and the pick it
passes, whatever put that pick first, and one text passes one brief by hand. Instead:
`waits-on` in its own file a pick that waits on a task, `make pool-hold` one for the GM's go.
