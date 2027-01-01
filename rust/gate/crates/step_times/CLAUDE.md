# `rust/gate/crates/step_times/` - each step's logged times beside its estimate and its own past

`make step-times` (F537): it reads the logs that stand, keeps a line a step a day in `karo-lane/step-times.jsonl`, and names what stands out. It times and builds nothing. Paths are
under `src/`.

| file | look here when |
|---|---|
| `steps.rs` | the command's words, which days are added, and who has been told that nothing is owed |
| `steps/settings.rs` | the limits, how they grow with a run's amount (`grows`) and the names of a project's steps, `.settings/step-times.json`; the estimates' file |
| `steps/read.rs`, `steps/line.rs` | which line of which log is a run of which step; what the guards counted of their runs on tool calls is read by `karo_os::guard_times` |
| `steps/worked.rs` | how many crates a run was of where its own line has no `crates`: a build by what cargo made for a reason of its own, a command, call or stage by its command's other lines; how many hook suites, and which whole commands are of suites |
| `steps/day.rs` | a day's line: the load taken out of each run, the slow runs and what they have in common |
| `steps/flags.rs` | when each of the four flags is raised and ended |
| `steps/page.rs` | what is printed: the table, `TEXT=1` for the daily run, `STEP=`, `DAYS=` |

**Comparing a change with what stood**: a first reading of 14 days takes a builder's own program some two minutes, the kept one about one. Each side reads in a scratch repository of its
own, so both run at once: `git init`, `.git/karo-events` a link to the logs, copies of `karo-lane/lane.jsonl` and `.settings/`. The kept program is the old side, `KARO_GATE_OWN_BUILD=1` the new.
Try a rule first with `fill-days` at 2 in the scratch `.settings/step-times.json`.
