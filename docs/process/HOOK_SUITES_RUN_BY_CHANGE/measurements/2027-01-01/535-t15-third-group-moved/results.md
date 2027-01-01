# The third group's mapped cases moved (535 T15, 2027-01-01)

By `make expected-suites READ=` of the six changed suites, then one run each by `make builder-checks` and by hand, at a load of 40 to 65 on 22 cores; no figure is a calm machine's.

| suite | sum of its needs, s | least run here, s | by its bar |
|---|---|---|---|
| builder-brief-hooks | 0.11 | 2.7 | past |
| builder-confine-hooks | 0.06 | 1.0 | within |
| discard-hooks | 0.14 | 1.1 | within |
| idle-tests-hooks | 0.86 | 10.1 | past |
| measure-hooks | 0.09 | 3.4 | past |
| review-round-hooks | 0.27 | 4.0 | past |

Cases run by each suite after: brief 9, confine 7, discard 8, idle 30, measure 13, review-round 38.

## Old and new by turns

`turns.sh <the commit before>`: the starts by bash's own trace of each suite, the seconds of processor by turns, old then new, at a load of 33 to 50. Least of three turns (two of review-round and idle-tests).

| suite | starts of the guard, old to new | of `jq` | processor s, old to new | starts left through the launcher |
|---|---|---|---|---|
| measure | 71 to 13 | 77 to 13 | 6.8 to 1.5 | 5 |
| builder-brief | 56 to 8 | 53 to 5 | 4.3 to 0.9 | 4 |
| builder-confine | 75 to 9 | 151 to 13 | 3.8 to 0.6 | 4 |
| discard | 56 to 10 | 52 to 6 | 3.1 to 0.7 | 5 |
| review-round | 70 to 25 | 82 to 22 | 9.8 to 3.1 | 14 |
| idle-tests | 29 to 20 | 7 to 5 | 4.6 to 2.9 | 5 |
| all six | 357 to 85 | 422 to 64 | 32.4 to 9.7 | 37 |

The sums of the six come to 1.53 processor seconds, so they stand 6 times above. What accounts for the rest: 37 starts through the launcher at about 0.2 s (0.19 and 0.24 from review-round and measure, 0.36 in a loop
of 20; the sums count one a suite, at a guessed 0.05), and 48 of the guard itself at 0.04 s where the sums count a decision alone, 0.001. Together 9.3 of the 9.7.

`look.sh` looks for each Rust test that a `move` row names: 104 looked for, 0 missing.

## A fault put in on purpose for each moved group

Each row of T14's `cases.tsv` marked `move`, 57 of them, one at a time: the guard's source changed, the guard's Rust tests run, the source put back. Every one turned red a test that the
map names for that very row. Seven needed a second look: two first faults turned nothing red (one stood on the wrong line, one is below), three turned red only tests of another row, and two had been noted against each other's row.

| moved group | the fault | a test of its row that went red |
|---|---|---|
| measure: 1 the refusal's words | `measure_hooks.rs`: `second EXPENSIVE measurement` to `second DEAR measurement` | `the_second_expensive_measurement_is_refused_once` |
| measure: 2, 3 an engine edit, a commit | `measure_hooks.rs`: `"git commit"` to `"git commitx"` | `an_engine_edit_and_a_commit_reset_the_streak_and_a_test_edit_does_not` |
| measure: 4 the cheap loop | `measure_hooks.rs`: `any(\|g\| g.full)` to `any(\|_\| true)` | `the_streak_counts_the_full_gates_a_command_runs_however_they_are_spelled` |
| measure: 5 the escape | `measure_hooks.rs`: `reset(&s.streak);` to `let _ = 0;` | `measure_ok_stands_aside_with_a_reason_and_refuses_without` |
| measure: 6 a second FULL=1 | `measure_hooks.rs`: `any(\|g\| g.full)` to `any(\|_\| false)` | `the_second_expensive_measurement_is_refused_once` |
| measure: 7 a mention | `measure_hooks.rs`: `!runs_done(cmd)` to `!cmd.contains("done")` | `the_streak_counts_the_full_gates_a_command_runs_however_they_are_spelled` |
| measure: 8 status | `measure_hooks.rs`: `measurements_since_reset` to `measurements` | `status_prints_the_count` |
| measure: 9 the reminder | `measure_hooks.rs`: `n != 1` to `n != 2` | `the_second_expensive_measurement_is_refused_once` |
| measure: 12 a gate soon after a green one | `measure_hooks.rs`: `age >= s.cadence_s` to `age >= 0` | `a_gate_soon_after_a_green_one_is_refused_once_a_green_run` |
| measure: 12b whose green gate | `measure_hooks.rs`: `== own` to `!= Path::new("")` | `the_green_gate_that_holds_is_the_gated_trees_own` |
| measure: 13 make perf, make test-full | `measure_hooks.rs`: `t == "done")` to `t == "done" or t == "perf")` and `FULL.is_match(text).unwrap_or(false)` to `FULL.is_match(text).unwrap_or(false) or text.contains("perf")` | `a_command_with_no_rule_is_not_a_measurement` |
| discard: a merge's own sides, the rest, and the cherry-pick | `discard_hooks.rs`: `code.contains('U')` to `code.contains('Z')` | `a_side_is_chosen_for_a_file_in_conflict_alone` |
| discard: the other spellings | `discard_hooks.rs`: `"restore" =>` to `"restorx" =>` | `every_spelling_that_discards_a_modified_file_is_refused` |
| discard: nothing is lost | `discard_hooks.rs`: `generated)` to `\|_\| false)` | `a_decision_s_generated_list_is_no_work` |
| discard: a worktree's removal | `discard_hooks.rs`: `Some("remove")` to `Some("rm")` | `removing_a_worktree_that_holds_uncommitted_work_is_refused` |
| discard: the desk's helper | `discard_hooks/desk.rs`: `"/tmp/desk-"` to `"/tmp/"` | `what_nothing_brings_back_is_named_and_own_scratch_passes` |
| builder-brief: the marker and the escape only mentioned | `builder_brief_hooks.rs`: `!builder_brief::stop_point(prompt)` to `!prompt.contains("BUILDER-BRIEF")` | `only_a_builder_s_dispatch_is_judged` |
| builder-brief: a marker the pool does not bear out, a bundle with no marker | `builder_brief_hooks.rs`: `.all(\|t\|` to `.any(\|t\|` | `a_marker_is_held_to_its_kind_its_jobs_and_the_pool` |
| builder-brief: a measurement that orders an edit, the bare escape | `builder_brief_hooks.rs`: `"measurement"` to `"measurementx"` | `a_measurement_brief_that_orders_an_edit_is_refused_narrowly` |
| builder-brief: a line that builds on another task's commit | `builder_brief_hooks.rs`: `build_on(text)` to `build_on("")` | `a_brief_line_that_asks_to_build_on_another_task_s_commit_is_refused` |
| builder-brief: a coverage ask under or above the block, in the third person; the block, a check's name, a told refusal, the escape | `builder_brief_hooks/coverage.rs`: `hit(&TERM, words)` to `false && hit(&TERM, words)` | `a_note_under_the_block_that_asks_a_coverage_run_is_refused` |
| builder-brief: a coverage ask beside a negation | `builder_brief_hooks/coverage/negation.rs`: `no\|not\|` to `nox\|` | `a_negation_that_governs_other_words_excuses_no_ask` |
| builder-brief: a STOP POINT written by hand | `builder_brief_hooks.rs`: `&& !builder_brief::stop_point(prompt)` taken out | `a_builder_s_brief_written_by_hand_into_the_coordinator_s_tree_is_held_to_the_marker` |
| builder-brief: a marked builder sent as another agent type | `builder_brief_hooks.rs`: `BUILDERS.contains(&kind)` to `BUILDERS.contains(&"zz")` | `a_marked_builder_is_dispatched_as_the_builder_agent` |
| builder-brief: each kind and a bundle, borne out by the pool | `builder_brief_hooks.rs`: `!KINDS.contains` to `KINDS.contains` | `a_marker_is_held_to_its_kind_its_jobs_and_the_pool` |
| builder-brief: a check, the claims round, a reader, a longer name, the reasoned escape | `builder_brief_hooks.rs`: `claims_round(prompt)` to `claims_round("")` | `only_a_builder_s_dispatch_is_judged` |
| builder-brief: SendMessage | `builder_brief_hooks.rs`: `judge(m, message, pool)` to `Said::Pass` | `a_brief_sent_to_a_reported_builder_is_held_to_the_knob` |
| idle-tests: 2 never in main | `idle_tests_hooks.rs`: `.clones/` to `nowhere/` | `only_a_session_clone_is_located` |
| idle-tests: 3b a session in a builder's tree | `idle_tests_hooks.rs`: `is_dir()` to `is_file()` | `in_the_develop_branch_layout_a_session_is_located_at_the_coordinator_s_tree` |
| idle-tests: 4b the skip | `idle_tests_hooks.rs`: `"0"` to `"9"` | `an_unchanged_clone_after_a_green_run_is_skipped` |
| idle-tests: 10 the seams | `idle_tests_hooks.rs`: `!Path::new(&root).starts_with(own_root)` to `true` | `the_seams_are_honored_only_in_a_fixture_outside_this_tree` |
| idle-tests: 11 the disable | `idle_tests_hooks.rs`: `!c.arm` to `false` | `a_stop_arms_once_and_never_while_disabled_or_in_main` |
| review-round: 3 the second dispatch | `review_round_hooks.rs`: `verdict_text.trim().is_empty()` to `true` | `a_later_round_is_rewritten_with_the_diff_and_the_verdict` |
| review-round: 4 the third dispatch | `review_round_hooks/snapshot.rs`: `old == new` to `old != new` | `a_later_round_is_rewritten_with_the_diff_and_the_verdict` |
| review-round: 5 a recovered FAITHFUL | `review_round_hooks.rs`: `"FAITHFUL"` to `"NOPE"` | `the_verdict_decides_the_round` |
| review-round: 6 the Review history | `review_round_hooks.rs`: `Review history` to `Review historyx` | `the_history_is_the_fallback_and_nothing_is_said_as_much` |
| review-round: 7 a history and no snapshot | `review_round_hooks.rs`: `if has_review_round(` to `if !has_review_round(` | `the_first_dispatch_snapshots_and_a_history_says_so` |
| review-round: 8 the escape | `review_round_hooks.rs`: `prompt.contains(TOKEN)` to `prompt.contains("ZZZ")` | `the_escape_refreshes_the_snapshot_and_needs_a_reason` |
| review-round: 9 the routing (feature 251) | `review_round_hooks.rs`: `!= TWIN` to `== TWIN` | `what_passes_untouched` |
| review-round: 10 an old value left behind, refused | `review_round_hooks/stale.rs`: `criteria == 0` to `criteria < 99999` | `an_old_value_refuses_the_round_before_it_is_spent` |
| review-round: 10 a dropped word alone, a clean search; 11 a search that failed | `review_round_hooks/stale.rs`: `said.ok() &&` to `!said.ok() or` | `a_search_that_failed_is_said_in_the_dispatch` |
| review-round: 8 NOT-REVIEWABLE (feature 266) | `review_round_hooks.rs`: `"NOT-REVIEWABLE"` to `"NOPE"` | `the_verdict_decides_the_round` |
| review-round: 9 the MODE line (feature 295) | `review_round_hooks.rs`: `hit(&WORD_EXCEPTION, words)` to `!hit(&WORD_EXCEPTION, words)` | `the_mode_is_read_with_precedence` |
| review-round: 10 the sixth round (feature 379) | `review_round_hooks/caps.rs`: `round_no <= SPEC_ROUND_CAP` to `round_no <= 99` | `past_the_spec_cap_the_arbiter_rules` |
| review-round: 10 a full reading after FAITHFUL | `review_round_hooks/snapshot.rs`: `= with["pass"].as_u64()` to `= None::<u64>` | `the_escape_refreshes_the_snapshot_and_needs_a_reason` |
| review-round: 11 a plan's third round | `review_round_hooks/caps.rs`: `round.over == 0 && !round.back` to `round.over < 99` | `a_plan_blocked_twice_goes_to_the_arbiter_and_one_cleared_between_at_its_fifth_round` |
| review-round: 12 another active feature, a block review, the rule alone, the ruling | `review_round_hooks/caps.rs`: `SECTION.captures(prompt)` to `SECTION.captures("")` | `a_section_dispatch_counts_the_section_it_names` |
| builder-confine: the other writes, the escapes, who is no builder | `builder_confine_hooks.rs`: `let said = confine(event, session, open, home);` to `let said: Vec<Answer> = confine(event, session, open, home).into_iter().take(0).collect();` | `a_write_elsewhere_or_in_the_git_directory_s_other_state_is_refused` |
| builder-confine: 477 T232 a git write | `builder_confine_hooks/stray.rs`: `return false;` at the head of the function | `a_git_write_after_a_cd_that_may_fail_is_judged_in_the_clone_too` |
| builder-confine: 472 T23 a plan read, refused, and its passes | `builder_confine_hooks.rs`: `!read.is_empty()` to `false` | `a_builder_s_read_of_a_plan_file_is_refused_naming_make_plan_section` |
| builder-confine: 472 T23 what reads a plan file | `builder_confine_hooks/plan.rs`: `plan-done.md` to `plan-donex.md` | `a_plan_file_is_plan_md_plan_done_md_or_one_under_archive_plan_done` |
| builder-confine: 468 T263 a long make in the background | `builder_confine_hooks.rs`: `filter(\|_\| builder(&event.input).is_some())` to `filter(\|_\| false)` | `a_builder_s_long_make_in_the_background_is_run_in_the_foreground` |
| builder-confine: 477 T413 a sleep | `builder_confine_hooks/sleep.rs`: `=> true` to `=> false` | `a_sleep_while_the_plan_review_is_unanswered_is_refused_naming_make_wait_reply` |
| builder-confine: S2365, S2453 trials and replays | `builder_confine_hooks/trial.rs`: `10.0` to `1000.0` | `the_trial_after_ten_minutes_of_them_is_refused_with_the_load` |
| builder-confine: 499 T20 a read over the bar | `builder_confine_hooks.rs`: `over.is_empty()` to `true` | `a_whole_read_over_the_bar_is_refused_naming_its_size_and_the_ranged_read` |
| builder-confine: S2771 a runner's wait | `builder_confine_hooks.rs`: `Some(ms),` to `Some(ms + 1),` | `a_runner_started_builder_s_wait_ends_before_its_cache_does` |
| builder-confine: 497 T09 a light tree | `builder_confine_hooks.rs`: `event.tool() == "Bash"` to `false` | `a_light_builder_s_builds_are_refused_and_a_rust_builder_s_pass` |

## What the guard takes as shipped

The Rust tests hand a guard its settings. Where a moved case had run on the shipped ones, three were then held by nothing:

- the open places of `builder-confine-hooks` (`OPEN`), found by the first fault of its first row, which stayed green. No old case held them either: a redirect to `/dev/null` is no write to the guard. Now
  `the_guard_s_own_open_places_are_the_scratch_roots_and_the_devices`, red with `/dev/` or `/tmp/claude-` dropped and with `/tmp/` opened whole.
- the cadence window of `measure-hooks` (3 hours, by the real clock). The suite keeps two cases for it, a gate 70 and one 240 minutes after a green one: the first red with the window at 0, the second with it at 99,999 s.

- the root that `idle-tests-hooks` takes for the repository's own, by which it ignores its test settings there (found by the plan's review). The suite keeps its old case for it, one run in the real tree.

The other three were read for the same, and nothing was found.
