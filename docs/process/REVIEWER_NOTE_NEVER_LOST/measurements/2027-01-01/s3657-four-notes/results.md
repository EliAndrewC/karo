# What became of the four notes on comparisons, launches and named work (S3657, 2027-01-01)

<!-- PROCESS: REVIEWER_NOTE_NEVER_LOST.coverage_judged_when_asked -->
Each part that `note-mark-check` called unanswered (`make note-marks NOTE=<id>`) was held against the cards, the question lists, the tools' own output and the GM's words in the note.
Nine parts stood at the start, and the judge of the new marks found four more in RN-239. None of the parts declined is asked for in the GM's words: each is the session's text kept with the note, or the text of a plan.

| note | what was left | its end |
|---|---|---|
| RN-071 | each kind's median and worst share read from the cache | **adopted**: taken for 2026-12-31 to 2027-01-01, and taken again with each 30-day reading (`AGENT_SHARED_PROMPT_IN_FILE/ident.json`, its self-assessment). Opus builders: median 84%, worst warm start 76% |
| RN-071 | where two launches of one kind first differ, and what sits there | **adopted**, in the same reading: for 353 builders one place, 17,838 tokens in, where Claude Code adds the folder and the git state. A byte cannot be given: no transcript holds the system prompt |
| RN-096 | land a batch past a red that `main` has, or hold the lane on one repair | declined, with the reason in `RED_CHARGED_TO_ITS_CAUSE/history.md`: the batch mends the red itself and then goes to `main`, as 534's FR-014 to FR-017 have it, approved by the GM on 2026-12-30. Until 534 is done the hold stands for `main` alone |
| RN-159 | waits for a compiler place beside a comparison | answered: `make measure-compare` prints them in its table of blocking by category, `waiting on a build slot`: 55.7 min in 34.4 tree-hours against 38.5 in 37.6, the eight hours to 18:57Z on 2027-01-01. Question 6 of `measurements.md` asks what each side's minutes hold up and sends its reader to that command |
| RN-159 | a band on those waits, reopened when a comparison turns round | declined: it guarded one test, whether a window was like the night of 2026-11-27, and nothing calls that test now. `DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load` takes the load out of a comparison instead, or calls it `cannottell` |
| RN-159 | landings refused before a gate | declined: a figure of one comparison, 19 of 50 on that night, asked of no later one. The refusals were of a landing each session made itself, and the lane has made them since |
| RN-239 | does a tool hold other starts back while named work is unworked or unlanded | answered: `make designate` does, where the GM wants that work alone (`POOL_TREES_KEPT_BUSY.designated_only`). By itself nothing does, declined with its reason in `BUILDER_SCHEDULING_POLICY/history.md` |
| RN-239 | does anything ask, while it is open, whether named work has moved, as the progress check of that night did not (found by the judge of these marks) | answered: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`. Its finding `priority-unmoved`, made each minute, says "a priority of the GM's, has neither landed nor moved for 60 minutes - ... start it, or tell the GM why it waits" and wakes the session. It last did so on 2027-01-01 at 18:06Z, for S3663 |
| RN-239 | `landed` said where `live` was meant | answered where it did harm: on that night the running tools were the old build for hours after the fix was in. `HOOK_AND_GUARD_BRANCH.guard_from_develop` now builds the shared tools from `develop` at each promotion: of 257 in the three days to 2027-01-01, half had them within 0.1 min and nine in ten within 4.9 (`lag.py`), so landed is live within minutes. A complaint is closed by what the GM sees (`GM_ESCALATIONS_FILTERED.complaint_proved`) and a process change is looked at for its use (`process_change_looked_at`). A check on the session's choice of the word in its messages is declined: no tool can tell which it meant, and the gap it hid is closed |
| RN-239 | of the faults a session files: how many are real, and how many were taken out again | answered: counted below. `TASK_IS_ITS_OWN_FILE.severity_said` has each filer say how bad a fault was, `theoretical` for one that never happened, and `PROCESS_REVIEWED_DAILY.short_changes_asked` counts each day what did not help |
| RN-239 | of those faults, how many are worth their cure, and those filed inside a feature | declined as a count: it takes a reader for each fault, some 700 of them, to weigh what it cost against its mend, for a fear the GM put as "maybe that's too extreme" and which the count below answers, and a feature's tasks are filed by the plan the GM approves. It is asked before the cure instead: question 1 of `task-handling.md` asks what the trouble costs, `BUILDER_SCHEDULING_POLICY.perf_by_benefit` what a task saves |
| RN-239 | every process asked what second way to do it exists, who uses it and why it was easier (found by the judge of these marks) | **adopted**: `DECISION_REMEASURED_AT_TRIGGER.standing_things_looked_at` lists them every 30 days, in any process; work on how tasks are handled is asked at once, by question 1 of `task-handling.md` |
| RN-239 | work already filed that the GM names in a message: nothing puts it on the list, or checks the session's word that it is at the front (found by the judge of these marks) | **open**, as the GM's own words ask for it and it needs code: filed as S3688. `priority_asked` reads their words at a new filing alone, and `priority-unmoved` watches listed names alone |

13 parts: 3 adopted; 5 answered already; 4 declined; 1 filed.

## Of the tasks the sessions filed, how many were bad ones

`python3 -I filed.py`, run at the repository root on 2027-01-01, over every closed standalone task. The GM feared that half "would turn out to be bad things that we shouldn't even be doing".

- Of 2,204 closed tasks 492 were withdrawn, 22%. The commonest reason is that the work was built already (some 130), then the audit of 2026-12-28 (68).
- Of 717 bugs 82 were withdrawn, 11%. Of the 179 whose filer said how bad they were, 8 had never happened.
- So about one in five, not half. What it leaves out: whether a bug mended was worth its mend, which only the look at each change says, and the tasks filed inside a feature.
