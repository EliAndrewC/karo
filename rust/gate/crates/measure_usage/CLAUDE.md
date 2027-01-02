# `rust/gate/crates/measure_usage/` - what each finished task took in tokens

The memory sampler writes this log; the crate reads neither the task times nor the sampler.
Paths are under `src/measure/`.

| file | look here when |
|---|---|
| `usage_log.rs` | the log of tokens and the weekly percentage, a line a finished task; its fields |
| `usage_log/report.rs`, `report/held.rs`, `report/memory.rs`, `report/week.rs` | `make task-time-turns-and-tokens`; its short table; its memory columns; what used the week, by hour and source |
| `usage_log/report/ttt.rs`, `ttt/` | `make ttt`, the report to show: its table and four tasks told; `short.rs`, those four in bullets, as the screen gets them; `page.rs`, the full report as a page; `look.rs`, its colors, faces and links; `whole.rs`, what a line cuts, kept for the hover; `told.rs`, a task told there from start to end; `text.rs`, the form a model reads, in two levels, short unless asked; `repair.rs`, a repair's steps with what stands under each, for the promotion report; `overlap.rs`, what ran together, for both reports; `sides.rs`, a group of it told, by the clock and added up; `names.rs`, each step's plain name and what it waits for; `story.rs`, the stretches, with `story/stretch.rs`, what one holds, and `story/rows.rs`, the rows of one command and its gaps; `calls.rs`, what kind of work a command was; `why.rs`, what it was for; `script.rs`, what a script is called; `parts.rs`, each step in the short report's words; `steps.rs`, compiles and needless ones; `repeats.rs`, `make format-repeats`, how often a task formats; a task's lines come from `pace`'s `changed.rs` |
| `usage_log/report/promotions.rs`, `promotions/` | `make promotion-report`: the time of each promotion and of its steps; `read.rs`, the logs to steps; `told.rs`, one told in parts end to end; `laid.rs`, a check's steps and a repair's in bullets that add up, what ran together in one; `idle.rs`, what ran again after it had passed and what ran by itself; the `sample-*.jsonl`, what their check fills them with |
| `usage_log/report/usage.rs` | `make usage-report`: what each type of agent used of the week, by `sources.rs`'s messages |
| `usage_log/report/as_page.rs`, `as_page/template.rs` | what the reports made by two templates of `.settings/` share: the command line, the page and its text written, the templates filled |
| `usage_log/report/validations.rs`, `validations/` | `make validation-report`: a validation, or a practice run of one, told by `promotions/`'s own parts; `read.rs`, the logs to batches and legs, and what a practice run is to keep; `stages.rs`, each stage's time, what it held up, waited for and did again; `weeks.rs`, the last weeks side by side and the crates first red there |
| `usage_log/handed.rs` | the line of a task its hand-in ended, read from the pool's log |
| `usage_log/list_prices.rs` | the models' list prices, the one table, `lane_dispatch`'s key spending on it too; what an unlisted version is priced as |
| `usage_log/report/rate.rs` | `make week-usage`: the week's points risen an hour, old figures and set-back weeks told apart |
| `usage_log/keyed.rs`, `usage_log/report/on_keys.rs` | what builders on an API key spent: which transcripts a launch on a key paid for, `lane_dispatch`'s `account/spend.rs` asking it too, and what an hour's line keeps of it; the points it would have been, added by `make week-usage`, `make usage-report` and `make work-price` |
| `usage_log/report/spend.rs` | the points of the week a piece of work spent since a moment, for `make work-price` |
| `usage_log/report/token_spend.rs` | `make token-spend`: the hours' tokens by price, whoever paid; the starts on a key; tokens a point of the week |
| `usage_log/report/throttle_spend.rs` | `make throttle-spend`: the tokens in six builder-hours; the builders' hours are `at_work.rs`'s, of `lane_facts` |
| `usage_log/report/busy_spend.rs` | `make busy-spend`: the tokens of the six busiest hours, beside the lesser of two paces of work; a task's lines come from `pace`'s `changed.rs` |
| `usage_log/report/high_effort.rs`, `high_effort/` | `make high-effort`: the kinds of builder and agent at high effort, and work no agent's name stands on; `set.rs`, what each was set at, from the history of `staging`; `runs.rs`, what each run ran at, from its transcript |
| `usage_log/report/yaml_errors.rs` | `make yaml-errors`: the finished tasks whose page GitHub shows with a YAML error, each header read by libyaml's port |
| `usage_log/after.rs` | the lines written later, and `make usage-fill` |
| `usage_log/read.rs`, `activity.rs`, `parts.rs`, `phases.rs` | a task's transcripts; what a turn was for; the clock's parts; `parts/held.rs`, what held a task up and what ran beside it |
| `usage_log/weeks.rs`, `sources.rs` | whose week a reading is; tokens by hour, the short reads' from `short_reads.rs` of `lane_facts` |
