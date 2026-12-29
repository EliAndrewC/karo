## A defect put off is held at the turn's end (2026-11-30, 461 T229)

- **Weighed**: whether a hook or a check was missing, which the GM asked in RN-058 of `F503/rulings-2026-11-30.md` after a defect of `make lane-stop`
  (464 T58) was left to the queue; and which words, tasks and answers such a hold takes.
- **Rejected**: `is open` alone, and waiting until a gate finishes, as words that put a defect off: a task is open while it is built, and
  waiting for a gate is work in hand.
- **Taken**: `deferral_held` with its escape; `lane_and_tools_only`, as features 461 and 464 (a CONVENTION); and `in_hand_passes` for a
  task ranked `[blocking]`, the class 461 T228 made from the same words, or held by a builder's tree. Answers RN-057 with `deferral_held`.
  Answers RN-058 with `deferral_held`. Answers RN-058 with `lane_and_tools_only`.
- **Reopens**: a crucial defect of the lane or the tools found waiting in the queue, its deferral not held; or `DEFER_OK` taken in more than 5
  of the last 50 landed tasks (a GUESS). That share is a bound from above: the guard log names no task, so each escape logged over the span of
  those 50 counts as a task of its own.

## A built task is not put off (2026-11-30, 461 T241)

- **Weighed**: a task whose hand-in had landed and whose box was still open, held as a deferral or passed.
- **Taken**: `in_hand_passes` covers it. The task's line names `main` and `staging` alone; `develop` came with the run list's reading of
  hand-ins, which the hold uses and which had counted it since 464 T80 (dfe1930945, 2026-11-29).
- **Reopens**: what reopens the entry above.

## A decision of its own (2026-12-25, 528 T69)

- **Weighed**: the ident that owns these rules, which cited a GUESS: `GM_ESCALATIONS_FILTERED`, `DEFECTS_FIXED_WHERE_FOUND`,
  `BUILDER_SCHEDULING_POLICY`, `EXPEDITE_BYPASSES_FULL_GATE`, `ESTIMATE_LISTS_WHAT_REMAINS`, or a new one.
- **Rejected**: `GM_ESCALATIONS_FILTERED`, which the code once cited: it keeps from the GM what he need not see; this asks the session to act.
- **Rejected**: `DEFECTS_FIXED_WHERE_FOUND`: it is met once a defect is filed, and this begins there.
- **Rejected**: `BUILDER_SCHEDULING_POLICY`: it orders the tasks as they are ranked, and does not ask whether one is ranked too low.
- **Rejected**: `EXPEDITE_BYPASSES_FULL_GATE`: it says how an urgent fix lands, once someone has called it urgent.
- **Rejected**: `ESTIMATE_LISTS_WHAT_REMAINS`, held at the same moment for another reason: either could go and the other stand.
- **Taken**: this ident. No rule's behavior changed.
- **Reopens**: the lane's and the tools' defects ranked by something other than the session's judgment.
- **Measurements**:
  - `measurements/results/2026-12-25T08-19-30Z/`: 2 holds, both on the rule's first day and both answered by the escape, and none since. The two features
    the code knows hold 1 open task between them, no defect of the lane. The fault is filed as S19.

## A defect is known by its own line (2026-12-26, S1859)

- **Weighed**: which tasks count, now that defects of the lane and the tools are filed as standalone tasks or under later features.
- **Rejected**: a longer list of features, which goes out of date the same way.
- **Rejected**: every open standalone task: most are no defects, and nothing is put off by saying that new work waits its turn.
- **Rejected**: a bugfix of any domain: one of the map engine holds up the maps and not every session.
- **Taken**: `lane_and_tools_only` asks the task's line, a bugfix of the tooling domain, in any open home. A bare `T<n>` is looked up in every
  open feature, as it was in the two. `make task-tag`, which the refusal prints, takes a standalone task.
- **Reopens**: what reopens the first entry; or, looked at on 2027-01-09, no hold at all since this entry though a message put such a defect off, or holds on
  more than ten turns in a day (a GUESS).

## The hold on words that put a defect off is taken out (2026-12-29, S2945; the GM)

- **Weighed**: a further attempt after 461 T229, 461 T241 and S1859, not enough because the rule was too loose: words alone cannot tell a defect left
  lying from one in hand, and the answer it took was a line on the GM's screen. The words mended once more, or the hold taken out.
- **Taken**: out, with `DEFER_OK`, and this decision is retired. `GM_ESCALATIONS_FILTERED.lapse_mended` reads a message for a fault that nothing mends, after
  the turn; the queue ranks a repair. The GM: "it feels like we're working around a problem rather than fixing it".
- **Rejected**: its words mended: S1859 mended which tasks it reads, and its next hold was wrong all the same.
- **Measurements**: `make guard-log GUARD=defer SINCE=2026-12-22T00:00:00Z`, 2026-12-29: 1 hold, on a note that needed none, answered by the escape.
- **Reopens**: a crucial defect of the lane or the tools that a final message put off, that `lapse_mended` passed over and that waited unranked.
