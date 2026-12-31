The status line says each fact once, counts only work under way or sure to start, and takes its words from a template

- `said_once`: a repair, a fix-up or a rebuild that a stage's phrase names as running is named nowhere else on the line. A repair the
  phrase names as queued, or one no phrase names, keeps its place among the builders. The repair of a red promotion stands in both: in the
  builders' count as `1rep`, and in promotion's phrase, without its number.
- `one_stage_at_a_time`: a hand-in that waits is counted for one stage alone: promotion while only `staging` holds it, validation once
  `develop` does. `make lane` splits its waiting count the same way.
- `at_work_over_allowed`: the line opens with the builders at work over the number the system allows, as in `6 / 6 builders`. That number
  is the setting `builders` (`MEASURED_MAX_BUILDERS`). A held tree with no live builder in it is not counted.
- `outside_count_apart`: builders that number does not bound stand apart from the counted ones: the light builders, whose trees
  compile nothing, as `doc`, and lane repairs, fix-ups and correctness-tier repairs as one sum,
  `6 + 2doc + 1rep / 6 builders`.
- `queued_leaves_out_held`: `queued` counts the run list's open tasks that a builder will get as trees free. A chain behind a queued task
  counts whole. A task that is held, or waits on one that is held or off the list, is left out. So is one that waits for a time, data, or a
  count, or is held off since its builder stopped before building; one held off till another task lands is counted by that task. While `make designate` stands it counts that work
  alone, by the same rule, and says `21 queued`, 0 too. With neither, it counts the tasks the ranking would hand out now.
- `words_in_template`: every word, its order and its conditions stand in `.settings/status-line.jinja`, and the code fills named
  fields with plain values. No test holds its wording. A template that does not read gives way to the last one that did, and the line says so.
- `since_first_entry`: `since` is the earliest entry of any change still in the stage. A snapshot or batch cut again does not reset it; a
  change's own ejection drops that change's entry.
- `stuck_means_idle`: promotion reads `stuck` only once a line of its runner's says what the red waits for, and no check of that
  runner's is running. Until then it reads `checking a red`. A red promotion with its repair filed reads `repairing` in place of
  `stuck`, with no cause and no `last landed`.
- `testing_where_a_test_runs`: promotion reads `testing` only once a check of the open snapshot has picked a crate to test or run a test. Before
  that, and where none is picked, it reads `checking`.
- `empty_while_scheduled`: the held trees with no builder in them are named only while the scheduler runs (`run-dispatch` at `runner`).
  A tree kept for a task that waits on purpose is not named; once its wait is over with nobody at work, it is.
- `busy_day_said`: once the coordinating session's turns today pass 300 (GUESS), the template has their number and three largest causes to
  print. It prints none of them now, at the GM's word (2026-12-25).
  The watchdog counts them from the session's transcript each minute. `make session-turns` prints each day's turns by cause, with the
  tokens read, and the words and lines written to the GM in turns they did not start; and those of these turns that ended with nothing to
  tell, by what woke them, those by a lone mark apart; and how many of them showed the GM a text (with the texts held back on a day when some
  were, 2026-12-25 to 28), and the session's verdicts on the wakes of hooks. The ended
  day's figure is given to the session with the GM's next prompt.

Nothing is refused, so there is no escape. When the line is redrawn, and when a held tree reads as empty, is `STATUS_SEGMENT_KEPT`.
