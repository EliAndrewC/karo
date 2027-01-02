# `rust/gate/crates/pace/` - the look at finished tasks, by which a slowdown of the builders is caught

`make pace KEEP=1`, run by the lane's runner every four hours (`lane_dispatch`'s `dispatch/run/pace.rs`): what the tasks finished since the last look took
beyond what each one's change needed, by the logs they left. It builds nothing. Paths are under `src/`.

| file | look here when |
|---|---|
| `pace.rs` | a look from its start to its row; `make pace-report` |
| `pace/figures.rs` | what a figure counts, and how a compiled crate is told as needed or not |
| `pace/busy.rs` | the load beside a look's times, over the spans in which steps ran |
| `pace/limits.rs` | the limits' file, `.settings/pace.json`, and which agent judges each figure |
| `pace/settings.rs` | whose limits and list of steps a look holds to: those of `develop` where it is kept, else of its caller's tree |
| `pace/finished.rs` | which tasks finished, their turns, and the commit and files of each |
| `pace/changed.rs` | the lines that given tasks changed, by commit, for `make busy-spend` |
| `pace/minutes.rs` | a task's minutes at work by the size of its change, and when its test lines count in that size |
| `pace/held_off.rs` | the minutes a task was rightly put aside, left out of those between two builders |
| `pace/waits.rs` | the other waits left out: the runner off, the pool paused, a hand-in, the queue after a hold |
| `pace/small.rs` | what the builds of a change of 1 to 10 code lines compiled, by why |
| `pace/costs.rs` | what each change of 1 to 10 code lines cost, a row a task, for the daily run alone |
| `pace/starts.rs` | `make test-starts`: the git starts and the seconds of the two crates that S2301 mended |
| `pace/crates.rs` | which crate a file is in, and which crates stand on which; `make crate-users` |
| `pace/costly.rs` | `make crate-costs`: what a week's edits of each crate cost in compiling, its own and the crates above, and the task that says to weigh a split |
| `pace/lines.rs` | the build lines of the event logs |
| `pace/turns.rs` | the session's turns an hour, right and needless |
| `pace/refusals.rs` | the Stops that a hook refused, for every ten messages of the GM's, by rule, which rule refuses in vain, and the most times one spoke in a day |
| `pace/standing.rs` | the one task of the session's own figures: open, landing, or on `develop` and judged |
| `pace/mends.rs` | whether a closed speed task lowered the figure it named, and when that is judged |
| `pace/promotion.rs` | promotion's four figures, each a change's: compiling, and the wait from `staging` to `develop`, each without and with a problem; the finished tasks landed an hour |
| `pace/stood.rs` | how long `develop` took no code while a change waited, the snapshots red by kind, and the rules' findings filed |
| `pace/waited.rs` | `make promotion-wait`: the longest that a change waited on `staging` over given hours, what held it, and what was taken out (S2464) |
| `pace/needless.rs` | `make needless-compile`: the minutes a finished task spent compiling libraries and tools it had no need to, and what is told apart (S2132) |
| `pace/refused.rs` | the steps that their reader refused and that still run, and those a day after the verdict |
| `pace/page.rs` | the page that the look's reader judges by, and what the daily run is told of its own figures |
| `pace/answers.rs` | the reader's answers taken: a cause filed, a named task put first and on the GM's list, and a figure without an answer filed |
