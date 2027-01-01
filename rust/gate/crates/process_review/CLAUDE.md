# `rust/gate/crates/process_review/` - the daily review of where the time went

A run is begun by the lane's runner (`lane_dispatch`'s `dispatch/run/review.rs`) after about a day's worth of finished tasks. Every limit of it is in
`.settings/process-review.json`. Paths are under `src/`.

| file | look here when |
|---|---|
| `run.rs` | a run from its first row to its last: which agent is asked next, and the commands |
| `run/settings.rs` | the settings' file, and the reports with their checklists |
| `run/said.rs` | the form of each agent's answers, and of the lines of `make step-times TEXT=1` |
| `run/estimates.rs` | the sentence and the size of a step that has none |
| `run/carried.rs` | the findings that the limit left, kept for the next run |
| `run/filed.rs` | which tasks are filed, and what is left for the next run |
| `run/landed.rs` | whether a task filed before helped |
| `run/changes.rs` | the report on the changes that fell short, `make changes-short` |
| `run/start.rs` | what loads into each main session, `make start-load`, and when a reading of it is due |
| `run/page.rs` | the page |
