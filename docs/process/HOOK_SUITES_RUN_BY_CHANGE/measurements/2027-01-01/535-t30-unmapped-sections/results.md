# The sections that 535 T10's map did not name (535 T30, 2027-01-01)

`cases.tsv` beside this has a row for each: sections 8, 14b, 16, 18, 18b and 7z of `test-escalation-hooks.sh`, section 3 of `test-make-only-hooks.sh`.
Two of its twelve rows stay, each a real run: `owed-done` by its shim name, and a wake's `systemMessage` in the form Claude Code reads. Ten moved: 16 cases
of `escalation-hooks` and 2 of `make-only-hooks` are out. Three Rust tests were lacking or too narrow, and were written or widened; the `note` cells say where.

## Old against new

Waited seconds of `make hooks-test SUITE=<suite>`, the version at 8ba81f0d9a and the new one by turns, 22 cores at a load of 33 to 44:

| suite | old | new | middle, old to new |
|---|---|---|---|
| escalation-hooks | 2.6, 10.5, 13.0 | 3.3, 2.7, 13.7 | 10.5 to 3.3 |
| make-only-hooks | 6.1, 20.3, 15.4 | 16.3, 6.0 | 15.4 to 11.2 |

The machine's load moves one version by five times, so these runs show no gain that can be told from it; the third new run of `make-only-hooks` was cut off.
Runs of the new versions outside the turns: `escalation-hooks` 5.6 and 7.6, `make-only-hooks` 8.0, 23.1 and 12.4. What is sure is the count of cases.

By their expected times `escalation-hooks` should take 0.35 s and `make-only-hooks` 1.02 s, so both are still past their bars, and
`tests/hooks/slow-suites.txt` says why.

## Faults put in on purpose, one for each moved group

The eight of the `questions` crate were planted together in one build, each in code of its own, and its tests run once (15 of 211 red); the one of `command_rules`
apart. The sources were put back after.

| section | the fault | a test that went red |
|---|---|---|
| 8 | a Stop outside a repository refuses | `outside_a_repository_nothing_is_said` |
| 14b | the reason a telling did not count is unsaid | `news_that_asks_is_told_only_with_its_question` |
| 16 | the words "fixed soon" hold a Stop | `words_on_a_defect_on_hours_or_on_a_landing_hold_no_stop` |
| 18 a landing | no words name a landing | `an_owe_whose_words_name_a_landing_is_refused_with_its_condition` |
| 18 main | no wait is on main | `each_wait_on_main_is_refused_with_its_form_on_develop` |
| 18b | the ready task is dropped from the Stop | `a_gm_held_task_whose_waits_landed_is_named_once` |
| 7z the line | the prompt hook drops it | `the_prompt_hook_prints_it_to_the_session_alone`, `a_hooks_wake_is_said_to_the_gm_and_asks_for_no_verdict` |
| 7z the list | the prompt hook drops it | `the_hooks_hand_him_the_list_on_his_return_and_refuse_an_answer_without_it` |
| make-only 3 | a refusal has no "Run this instead" | `each_refusal_names_what_to_run` |

Not planted: 14b's closing by a note or by words never written, and the Stop's half of 7z's list. Their tests assert them and were not seen red.

`look.py <start>` prints the figures of this task's look.
