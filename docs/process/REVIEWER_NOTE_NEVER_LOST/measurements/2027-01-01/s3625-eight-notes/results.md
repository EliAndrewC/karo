# What became of the eight notes on landings, builders, tests and faults (S3625, 2027-01-01)

<!-- PROCESS: REVIEWER_NOTE_NEVER_LOST.coverage_judged_when_asked -->
Each part that `note-mark-check` called unanswered on 2027-01-01 (`make note-marks NOTE=<id>`) was held against the cards, the question lists, `.settings/pace.json` and the GM's own words in the note. Read by one builder, by hand.

| note | what was left | its end |
|---|---|---|
| RN-058 | a check on the session that puts a crucial defect off | answered: `GM_ESCALATIONS_FILTERED.lapse_mended`, for a fault named with nothing that mends it. One filed is ranked by the next row. The hold on the words themselves went out on 2026-12-29, on the GM's word |
| RN-058 | such a defect ranked first | answered: `BUILDER_SCHEDULING_POLICY.stopped_bugfix_blocking` and `rank_order`; `TASK_IS_ITS_OWN_FILE.severity_said` asks each bug how bad it is, and a showstopper is `[blocking]` by itself |
| RN-058 | landed at once, with no reminder from the GM | answered: `EXPEDITE_BYPASSES_FULL_GATE.mends_what_stops_it`, where the session asks nobody |
| RN-074 | how long a clean landing takes, and what sets the spread | answered: question P1 of `review-promotion.md` asks each day of the longest run without a problem whether what it carried explains it; `wait-to-develop-min` has a limit of 15. The lane of 2026-12-05 is gone, so its own spread was not looked for |
| RN-096 | an uncovered line that reached `main` by the direct route | answered: `COVERAGE_FLOOR_FULL.direct_route_unasked` decides it so: the next batch's gate measures it |
| RN-096 | the lane held for a red that is `main`'s own | answered: `RED_CHARGED_TO_ITS_CAUSE.develop_asked_first` charges no change for it, and work goes to `develop` without waiting for `main` |
| RN-096 | a coverage run of 373.6 s in the lane | answered: `COVERAGE_FLOOR_FULL.landing_tier_only`: promotion runs none |
| RN-159 | tokens by kind and by who spent them, the coordinator's too | answered: `TASK_USAGE_LOGGED.spend_by_rule` by agent, `week_and_hours_logged` by source and model for each hour, which holds the coordinator's |
| RN-159 | the size of a task beside its figures | answered: `work-min-to-10` to `work-min-over-150` of `.settings/pace.json` judge by the lines changed (`TARGET_TIME_RATCHETED.finished_tasks_looked_at`). Not in `make measure-compare`: the text of a plan asked it of one comparison, which was made |
| RN-195 | a step for whoever writes a test | **adopted**: question 5 of `docs/process/rust-code.md` |
| RN-195 | a standing watch on tests | answered: question T3 of `review-tasks.md` and `crates-tests-slower`. Tests on a real program cannot grow in number past `real_git_tests_kept_few`'s cap. The exceptions are not counted apart: declined |
| RN-229 | a fault met again after its fix reopens the cause | answered: `PROCESS_CHANGE_NAMES_ITS_RULE.block_asked` and `every_case_counted` for the process; `GM_ESCALATIONS_FILTERED.correction_names_question` for the second bug of one cause, and `complaint_proved` for what the GM sees again. A minor bug that bears on no rule is not followed |
| RN-239 | the times of each piece of work the GM named, against what started in between | answered in part by `make passed-over`, which lists the starts before a weightier task; a report of landed and live times is declined. The complaint itself is open (`make complaints`, the third) |
| RN-239 | `landed` said where `live` was meant | answered: `GM_ESCALATIONS_FILTERED.complaint_proved` closes by what the GM sees, never by a landing; `DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at` asks whether a change is used |
| RN-239 | faults filed by the session: real, worth their cure, taken out again | answered: `severity_said` has a word for a fault that never happened, worth 0 points; question 1 of `task-handling.md` asks what it costs; `PROCESS_REVIEWED_DAILY.short_changes_asked` counts what was taken out |
| RN-250 | tasks that compile far more often than others of their size | answered: question T7 of `review-tasks.md`, whose bar grows with the lines changed, and the reader of causes asks why |
| RN-250 | runs for each request falling toward one | declined: a change in several crates rightly makes several; the needless runs have limits (`builds-without-an-edit`, `same-text-again`) |
| RN-250 | crates rebuilt near those expected | answered: `moved-s` and `compiled-before-s`, looked at every four hours |
| RN-250 | part of the standard reporting | answered: `make ttt` gives compiles beside crates compiled, and the daily review reads it. `make builders-table` has the two numbers in one column |

19 parts: 17 answered already by a rule the mark did not name, two of them with a piece declined; 1 adopted; 1 declined.
