# `.settings/` - what was set, and what can be

Look here when a check or target behaves by a switch, knob or policy and you need to see or change it; most change through
their own make target, named in each entry.

<!-- PROCESS: MISSING_SETTINGS_RECORD_SAID.never_read_as_unset -->
Three hold what was set, each TOML and only what differs from the default, with who set it, when and why: `switches.toml`, `step-back.toml`,
`builder-policy.toml`. One with nothing set stays, holding its comment: move or delete it and a tool finds no file, which it says,
never taking the setting as unset.

- `switches.toml` - the iteration switches (`claims`, `port`, `research`: `make switches`) and the tiers' knobs (`make tiers`).
<!-- PROCESS: SETTING_CHANGED_WITHOUT_TASK.row_not_a_constant -->
- `knobs.json` - the list of the tiers' knobs whose values `switches.toml` holds: what each takes, its default, what it sets and why the
  default. A knob is added or reworded here, with no Rust but its reader's, which gives the name as text to `value`, `number` or `count` of
  `rust/guard/shared/lane_facts/src/knobs.rs`, or to `whole` or `seconds` of `rust/guard/shared/lane/src/tiers.rs`.
  A changed default or `takes` of a knob in `rust/guard/shared/lane_facts/src/knobs/built_in.json` is changed there too.
  - `place` says how a value of it is judged: `sheet` (its page in `sheets/`), `sheet: <page>` (one it shares), `general` (`sheets/general.md`), or `never moved: <why>`. A row
    without one is refused. `claims`, `port` and `research` have rows for this; `set-by` names the commands that set them.
<!-- PROCESS: CHECK_AGENT_PINS_ITS_TIER.set_by_command -->
- `agent-models.json` - the model and effort each agent of `.claude/agents/` runs on, a row an agent: why, and whether that was tried on
  recorded cases (`trial`), its real runs read (`live`) or neither (`no`), with when and where. `make agent-model` lists them, those not
  measured first, and sets one, its row and its file together. The builders' are the settings `builder-model` and `builder-effort`.
  Its place - `sheets/model-and-effort.md`, which judges the builders' two settings too, by a trial or a reading of the agent's runs that its row names.
<!-- PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at -->
- `pace.json` - the limits that the four-hourly look at finished tasks holds each figure to (`make pace-report`): what a figure counts, which one agent judges it, how
  much of it a change needs, the limit and its reason, read as the tree has them, with no Rust to change.
  Its place - never moved: a limit says what the work should take, so it changes with that reason, in a task that argues it, and never
  because today's figures stand above it.
<!-- PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged -->
- `step-times.json` - what `make step-times` calls a step of each log, the top of each size an estimate may give, and the limits by which a step is flagged and let off again. All are GUESSES.
  Its place - never moved: a limit changes with its reason, in a task that argues it, and never because today's steps stand past it.
- `step-estimates.json` - how long each step of our tooling should take, one of six sizes, worked out from what it accomplishes by an agent that sees neither its
  code nor its present time (537 T03). Never written by hand: when a size may change is in `docs/process/question-lists/expected-times.md`.
- `sheets/` - the figures a setting's value is judged by, a page a setting or for several alike; its `CLAUDE.md` holds their form. What each trial showed is in
  `.tooling/logs/setting-trials.jsonl`, written by the tool alone (`make trials`).
<!-- PROCESS: SETTING_CHANGED_WITHOUT_TASK.result_stands_while_near -->
- `results.json` - what trials and measurements have settled, each answer with the figures it held under and how far each may move, `40%`
  meaning to 1.4 times or to 1.4 times less (`make settled`). Add yours when something will rest on it: `null` for a figure no record holds.
  One taken again replaces the old, with its new date.
  Its place - never moved: a record of what was found; how far a figure may move is a GUESS, changed where an answer proved false or was owed for nothing.
- `split/` - which files are the factory's, the map project's and the project settings, for `make split-count`; its `CLAUDE.md` says how to
  place a file.
  Its place - never moved: a list of where files belong, corrected where a file is on the wrong side, and no figure judges it.
- `project/` - what this project tells the tools about itself, a file for each kind of thing, read from the tree a command works in by
  `rust/guard/shared/project`. `names.toml` holds its names: folders, files and lists, each under the key the code asks for, where its builds go (`builds`) and what its compilers' processes are called (`compilers`) among them, and in `[addresses]` where the project's branches are read on the web, in `[state-backup]` where its tooling state is kept. A name the tools need is
  added there and never written in their code. A list a project does not give is, for the readers by `list_or_own`, the one of `built-in.toml`, compiled into the tools, which a test holds to `names.toml`: it gives an empty one for none. `projects.toml` lists the projects the container holds, each by its path and its folder, and names
  the other one worked, read by `src/projects.rs` there: `make project-add` writes a row, `other` is changed by hand. `push.toml` holds the rows of the project's own work in the push's checks (`src/push_rows.rs`; a project with none is asked the tools' own). Every other file lists programs the tools start and build on none of, one kind to a file, each
  `<name> = "<program and its words>"`, read by `src/listed.rs` there and started by `rust/guard/shared/os/src/listed.rs`: `commands.toml` holds the
  commands (`reviews-owed`: the reviews it owes, for the hourly checkpoint; the verbs of `karo-gate` that are the project's), `measures.toml` the reports `karo-gate measure` starts for a name that is none of its own. A Rust one is started as `karo-gate.sh project <its folder>`. This project's own programs stand in `rust/maps/`. `decisions-elsewhere.json` lists the process
  decisions cited here whose cards another project holds, each with the rules cited, read by `karo-gate check process-idents`. Edited by hand.
  Its place - never moved: the names of what stands in this repository, and no figure judges them.
- `builder-policy.toml` - who gets a free builder (the scheduling policy's class lines; a feature's rank is `make feature-rank`'s, outside git), set by the GM's words alone, and the
  points of the number that orders the queue where no class is named, set by replay.
  Its place - never moved: the class lines are the GM's; the points are weighed again by the replay of S2451, never tried live.
- `task-labels.toml` - the labels a task may carry, how each is found and the weight it starts with; `make labels` sets a weight or adds a label
  over it, outside git.
  Its place - never moved: a weight is the GM's, set by `make labels` with no trial, and stands before what is here.
<!-- PROCESS: STATUS_LINE_SAYS_EACH_ONCE.words_in_template -->
- `status-line.jinja` - the status line's format: a Jinja template holding its every word, over the fields `karo-gate lane segment` fills
  (`rust/gate/crates/lane/src/segment/format.rs`). The coordinating session edits it directly, no Rust; `make status-line DRAFT=<file>`
  tries a draft.
- `promotion-report.html.jinja`, `promotion-report.txt.jinja` - `make promotion-report`'s page and its short text for a model: every word, the order and
  the look, over the fields `rust/gate/crates/measure_usage/src/measure/usage_log/report/promotions.rs` fills. Edited directly, no build;
  `make promotion-report CHECK=1` says whether they read.
- `usage-report.html.jinja`, `usage-report.txt.jinja`, `usage-report.toml` - the same two of `make usage-report`, over the fields that
  `rust/gate/crates/measure_usage/src/measure/usage_log/report/usage.rs` fills, and the list of the kinds of builder and the types of agent: the group each
  stands in and what it does, in plain words. A new agent gets its line there; `make usage-report CHECK=1` names those that lack one.
<!-- PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved -->
- `usage-savings.json` - the landed changes that made tasks cheaper, each with its commit and its measurement, which the reports of the week's usage
  (`make week-usage` and its four siblings) take off what they ask of later tasks before they believe a low number. Empty until a saving needs it.
  Its place - never moved: a record of what was measured.
- `ttt/` - the page of `make ttt`: `report.jinja` its order, table, headings and sentences, `page.jinja` its look, `words.toml` what each step and each
  `make` command is called. Edited directly, no Rust; `make ttt CHECK=1` says in a second what is wrong with them, and one that does not read gives way to
  the last that did. A new key or field is a change of `rust/gate/crates/measure_usage/`, whose `ttt/built_in/` holds the words for a file that lacks one.
- `validation-report.html.jinja`, `validation-report.txt.jinja` - the same of `make validation-report` (its fields: `validations.rs` beside that file).
- `report-parts.html.jinja`, `report-parts.txt.jinja` - what the pages, and the short texts, of those two reports have in common: the steps' plain names, the
  look, how a step is told. A change here shows on both, so both commands' `CHECK=1` is asked.
- `step-back.toml` - the hourly step-back checkpoint, `off` to suspend it (`make step-back-off`, `make step-back-on`).
  Its place - never moved: an on/off switch, set on the GM's word and unmoved since 2026-10-21.
Lists that stood here are beside the tools that read them, under `rust/gate/crates/` but for the last: in `checks/`, `builder-steps.json`
(`make builder-steps`), `ledger-readers.jsonl`, `md-rolling.jsonl`, `md-size-baseline.jsonl` and `tool-registry.json`; in `process_checks/`,
`process-citation-baseline.jsonl`; `claims/claims-deferred.json`,
`tree/ratchets.json`, `trials/work-budget.json` and `rust/phases/known-seeds.txt`. The folder was `docs/settings/`
before: write `.settings/`.
