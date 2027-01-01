# 538 T20: the next task picked beside a stopped task's start

The test `flow::tests::stopped::a_stopped_builder_s_task_is_named_first_and_briefed_again_in_its_tree` under `make under-load`, several copies at
once beside 4 busy loops, on 2027-01-01 (UTC). A run cut by the bound had not ended, so it says nothing.

| | copies | load | finished | red | cut |
|---|---|---|---|---|---|
| before the fix, 03:31Z | 6 | 83 to 102 | 23 | 3 | 6 |
| after it, 04:05Z | 6 | 87 to 111 | 12 | 0 | 6 |
| after it, 04:08Z | 8 | 123 to 146 | 82 | 0 | 8 |

A red run's output shows the cause: at a builder count of 1, the sweep that started 900 T01 again picked 900 T02 as well.

The live runner, by `starts.py 2026-12-24T00:00:00Z` at 03:50Z: 0 starts refused for a live builder in their tree, 50 stopped tasks started again,
7 passes that started a new task too. The last may each have had a free place for it: the script does not know the count of that hour. By `gaps.py
2026-12-30T00:00:00Z`: a median of 35.5 s from a place freed to its next task.
