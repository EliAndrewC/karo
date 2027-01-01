// The landing's phase lines. Each step of a landing writes one `Phase` line to the event log at its end, so that its first pass,
// its gate, the claims wait and its push can be timed apart, and the landing writes a last `end` line with its exit code, the
// tasks it was asked to land and whether its push went out (`landed`), whether it landed, was refused or failed. The readers, the
// task time breakdown of `make task-time` among them, count refused landings and the landings of a task from that one line. The
// lines go through the writer the hooks use and are filed in the landed feature's log, also for a task never started in the
// clone.
//
// Every part of the landing is booked to one step:
// - `carry`: the landed tasks' done commits HEAD lacks, carried first ([`super::carry_done`]) - written only where one waits;
// - `cheap`: the first pass (every cheap refusal, [`super::cheap`]), and inside its span one line a check, `pass:<name>`
//   ([`Land::pass_step`]), as a hand-in's has, with the checks a landing alone asks: `writer`, `hold` and `gate-held`.
//   `task-rows`, `records:rows`, `ledger` and `hold` are asked of one feature of the batch at a time, a line each;
// - `gate`: the second pass whole ([`super::long_runs`]) - the delta's engine reads, the green-gate stamp, the gates it names or
//   the machinery's guard suites, a landing cohort run alone, what they regenerated filed, the work-budget review;
// - `cohort`: `make cohort-landing`, beside the gate or after it - inside the `gate` line's span, never past it;
// - `claims`: the wait for the claims round and the ledger rows its passes owe;
// - `push`: the one push;
// - `end`: the landing from its arguments read to its verdict. Where the push went out (exit 0, or 3 with other sessions' edits
//   merged) it is written at that moment, `landed` true and its code the push's, so no later stop leaves a pushed landing reading
//   unlanded; else it is written at the landing's exit, `landed` false;
// - `after-push`: the push's tail, after the `end` - the fresh block's start and the work-budget view. An error there is this
//   line's code, and the landing's `end` stands.
//
// A step that did not run writes no line (a refused first pass writes `cheap` and `end`). A hand-in or a landing that INT or TERM
// stops writes `after-<step>` from its last step's line to the signal, marked `cut` ([`rest`]).

use std::cell::RefCell;
use std::path::Path;
use std::time::SystemTime;

use karo_event_log::guards::event_log_hooks::{
    append_row_with, append_rows_with, phase_row, steps,
};
use karo_text::env::Rooted;
use serde_json::{json, Value};

use super::Land;

use karo_gate_land_base::run_target;

impl Land {
    // One step timed: `go` run, its line written at its end with its exit code, 1 where it failed with an error.
    pub fn phase(
        &self,
        step: &str,
        go: impl FnOnce() -> Result<i32, String>,
    ) -> Result<i32, String> {
        let began = karo_event_log::guards::event_log_hooks::began();
        let done = go();
        self.phase_line(step, began, code_of(&done));
        done
    }

    // A step's line, `began` its start, `code` how it went.
    pub(super) fn phase_line(&self, step: &str, began: SystemTime, code: i32) {
        let tasks = self.landing_tasks.borrow();
        let _ = append_row_with(
            &self.root,
            Some(&self.landing_feature.borrow()),
            row(&self.root, step, began, code, &self.make_target, &tasks),
            self.root.reader(),
        );
        let mut fields = serde_json::Map::new();
        fields.extend(tasks.first().map(|t| ("task".to_owned(), json!(t))));
        rest(step, || {
            steps::writer(
                &Rooted::process(&*self.root),
                "land",
                &self.make_target,
                fields,
            )
        });
    }

    // The landing of `tasks`, its `end` line written whatever it comes to - at the push, where it went out ([`Land::end_now`]), else at
    // its exit; `began` is when its arguments were read.
    #[cfg(test)]
    pub fn landing(
        &self,
        d: &Path,
        tasks: &[String],
        note: &str,
        began: SystemTime,
    ) -> Result<i32, String> {
        self.landing_of(&[super::Group::one(d, tasks)], note, began)
    }

    // The landing of one feature's group or several features' ([`super::groups`]), its `end` line written whatever it comes to.
    pub(super) fn landing_of(
        &self,
        groups: &[super::Group],
        note: &str,
        began: SystemTime,
    ) -> Result<i32, String> {
        self.began.set(Some(began));
        let done = self.land_groups(groups, note);
        if !self.ended.get() {
            self.end_now(code_of(&done));
        }
        done
    }

    // The landing's `end` line, now, once: its code, the tasks asked, and whether its push went out.
    pub(super) fn end_now(&self, code: i32) {
        self.ended.set(true);
        REST.take();
        let began = self.began.get().unwrap_or_else(SystemTime::now);
        let tasks = self.landing_tasks.borrow();
        let mut line = row(&self.root, "end", began, code, &self.make_target, &tasks);
        line.insert("landed".into(), Value::Bool(self.pushed.get()));
        let _ = append_row_with(
            &self.root,
            Some(&self.landing_feature.borrow()),
            line,
            self.root.reader(),
        );
    }
}

// The hand-in's phase lines. `make builder-done` holds a builder in the foreground, for minutes at worst, and these lines say on
// what. Each step writes one line, `src` [`HAND_IN`] - never `land`, whose lines the readers count as landings - with the make
// target it ran under (`builder-done`), its first task and its feature:
// - `found`: the pool tree found and its refusals asked;
// - `ready`: the tree's start read, its scratch ref looked for and today's refusals asked (`Found::unready`); for a fix-up or an
//   integrate repair its entry, its HEAD and `Found::unfit`;
// - `base`: `staging`'s tip read;
// - `resume`: a standing hand-in's stop read again - its base file, the paths still unmerged resolved by their rules, its end
//   verified;
// - `apply`: the scratch commit, the tree detached at the base, the work applied there;
// - `settle`: the apply's outcome settled - the re-run's form, the rules' list, everything staged and the markers scanned; for an
//   integrate repair its Decisions list, its code the refusal's;
// - `write`: what the hand-in writes into its tree before its checks - the plan's roll-over, the generated lists, the ledger's rows. None
//   where a write failed;
// - `first-pass`: the hand-in's checks before its commit, its code 1 where they refused - a few of its own, for a fix-up
//   which rule of a process decision it changes, never the landing's first pass;
// - `tick`: the hand-in's own tick, its code 1 where it refused;
// - `commit`: the work staged and committed on the base;
// - `swap`: `staging` moved to the commit, its code 1 where another hand-in moved it first; for a fix-up its batch
//   ref moved;
// - `carry`: a lost swap's commit applied onto the tip that stands, before its `settle` or `commit` again;
// - `keep`: the commit kept, the tree released, the next dispatch printed;
// - `lane-start`: the lane's runner started, written by the binary;
// - `end`: the hand-in whole, its exit code.
//
// A landing's own first pass has one line a check inside its span, `pass:<name>`
// ([`Land::pass_step`]): `history`, `task-rows`, `records`, `ledger`, `others`, each gate by its script's
// name, and `push-checks`. The parts of `records` have a line each inside its span: `records:rows`, `records:carries` and
// `records:known`. They are written under `land` (above).
//
// Two stretches no step holds are written as parts of the step after or before them, outside its span: `found:make`, from the start of
// the make to the program's reading of its arguments, and `ready:kept`, the scratch files set aside and the work kept as a commit.
//
// Inside some steps' spans there is one line a part, `<step>:<part>`, each code 0 (`Found::part`), written just before its
// step's. The time of these steps does not follow the size of the work, so their own line could not say which part ran long:
// - `apply:scratch` (the commit the work was kept in made the scratch commit, or everything staged and one made), `apply:detach` (the
//   scratch refs and the base file written, and no more since the scratch commit takes HEAD off its branch) and `apply:pick` (the work and
//   the base joined, the tree brought to it, and the verified end);
// - `write:own` (the feature's own files and the make page), `write:lists` (the decisions' `refs.json` and the claims' moved rows) and
//   `write:rows` (the ledger's rows, once a hand-in);
// - `keep:claims` (the claims the work owes a check, read while the hand-in holds the tree), `keep:refs` (the done refs), `keep:log`
//   (the pool log's `done` line), `keep:arbiter` (a round arbiter's pending fix kept on the commit), `keep:release` (the tree
//   released), `keep:marks` (the tasks' starts ended), `keep:next` (the next dispatch, the scheduling policy's pick) and `keep:list`
//   (the done refs `staging` does not hold). A fix-up or an integrate repair writes `log`, `release` and `marks` alone;
// - `tick:stage` (everything staged and the staged paths read), `tick:index` (the index written), `tick:root` (the tree's root
//   read), `tick:report` (a closing tick's feature report asked) and one `tick:tick` for each task ticked.
//
// A step that did not run writes none, and a landing's own first pass writes none of these. Read them with `jq
// 'select(.src=="hand-in")'` over `karo-events/*.jsonl` in the git common directory, which every tree shares.
pub(super) const HAND_IN: &str = "hand-in";

// One line of a hand-in's: its step's name or its part's (`<step>:<part>`), its span, the processor seconds the span took, its
// children's among them, none where its start was not read for them, the bytes they wrote, a part's none, and its code.
pub struct Line {
    pub name: String,
    pub span: (SystemTime, SystemTime),
    pub cpu: Option<f64>,
    pub wrote: Option<u64>,
    pub code: i32,
}

// The line of a hand-in's step that ends now, filed in `feature`'s log from `root`, the builder's tree.
pub fn hand_in_line(
    root: &Rooted,
    of: (&str, &[String]),
    step: &str,
    began: SystemTime,
    code: i32,
) {
    hand_in_step(root, of, Vec::new(), step, began, code);
}

// [`hand_in_line`] of a step whose `parts` ended before it, their lines just before its own. All of them are filed at once: where a line
// goes is asked of the disk, and one answer holds for the lines of one moment.
pub fn hand_in_step(
    root: &Rooted,
    (feature, tasks): (&str, &[String]),
    parts: Vec<Line>,
    step: &str,
    began: SystemTime,
    code: i32,
) {
    let mut lines = parts;
    lines.push(Line {
        name: step.to_owned(),
        span: (began, SystemTime::now()),
        cpu: karo_os::cpu::since(began),
        wrote: karo_os::cpu::wrote_since(began),
        code,
    });
    hand_in_spans(root, (feature, tasks), lines);
    rest(step, || {
        let fields = serde_json::Map::from_iter([
            ("task".to_owned(), json!(tasks.first())),
            ("feature".to_owned(), Value::from(feature)),
        ]);
        let make = run_target(Path::new("/proc"), std::process::id());
        steps::writer(root, HAND_IN, &make, fields)
    });
}

// The lines of spans already ended.
pub fn hand_in_spans(root: &Rooted, (feature, tasks): (&str, &[String]), lines: Vec<Line>) {
    let make = run_target(Path::new("/proc"), std::process::id());
    let row = |line: Line| {
        let mut row = phase_row(HAND_IN, &line.name, line.span, line.code, &make, root);
        row.insert("task".into(), json!(tasks.first()));
        row.insert("feature".into(), Value::from(feature));
        row.extend(line.cpu.map(|s| ("cpu".to_owned(), Value::from(s))));
        row.extend(line.wrote.map(|b| ("wrote".to_owned(), Value::from(b))));
        row
    };
    let rows = lines.into_iter().map(row).collect();
    let _ = append_rows_with(root, Some(feature), rows, root.reader());
}

thread_local! {
    // the step held for a signal since the last step's line
    static REST: RefCell<Option<karo_os::steps::Held>> = const { RefCell::new(None) };
}

// PROCESS: GATE_TIME_ATTRIBUTED.parts_with_total
// `step`'s line is written: until the next one, a signal writes `after-<step>`. Nothing is held past the last lines of a run.
fn rest(step: &str, write: impl FnOnce() -> karo_os::steps::Write) {
    let last = ["end", "lane-start", "after-push"].contains(&step);
    let held =
        (!last).then(|| karo_os::steps::open(&format!("after-{step}"), SystemTime::now(), write()));
    REST.set(held);
}

impl Land {
    // One check of the first pass timed: its `pass:<name>` line, code 1 where it raised.
    pub(super) fn pass_step<T>(
        &self,
        name: &str,
        go: impl FnOnce() -> Result<T, String>,
    ) -> Result<T, String> {
        let began = karo_event_log::guards::event_log_hooks::began();
        let done = go();
        self.pass_line(name, began, i32::from(done.is_err()));
        done
    }

    // A first-pass check's line, a hand-in's or a landing's own. A check asked once a feature of the batch writes a line for each.
    pub(super) fn pass_line(&self, name: &str, began: SystemTime, code: i32) {
        let step = format!("pass:{name}");
        if self.hand_in.borrow().is_none() {
            self.phase_line(&step, began, code);
            return;
        }
        let tasks = self.landing_tasks.borrow();
        let feature = self.landing_feature.borrow();
        hand_in_line(&self.root, (&feature, &tasks), &step, began, code);
    }
}

// The `end` line of a landing refused before it began (no note, no feature directory), filed in the feature its `F=` names where
// it names one.
pub fn end(
    root: &Rooted,
    feature: &str,
    tasks: &[String],
    began: SystemTime,
    done: &Result<i32, String>,
    make: &str,
) {
    let mut line = row(root, "end", began, code_of(done), make, tasks);
    line.insert("landed".into(), Value::Bool(false));
    let _ = append_row_with(root, Some(feature), line, root.reader());
}

// A step's exit code: its own, or 1 for an error, as the landing itself then exits (`finish`).
fn code_of(done: &Result<i32, String>) -> i32 {
    done.as_ref().map_or(1, |c| *c)
}

// One line of the landing's, in the one form (`phase_row`).
fn row(
    root: &Path,
    step: &str,
    began: SystemTime,
    code: i32,
    make: &str,
    tasks: &[String],
) -> serde_json::Map<String, Value> {
    let mut row = phase_row("land", step, (began, SystemTime::now()), code, make, root);
    if let Some(first) = tasks.first() {
        row.insert("task".into(), Value::from(first.as_str()));
    }
    if step == "end" {
        row.insert("tasks".into(), json!(tasks));
    }
    row
}

#[cfg(test)]
pub mod tests;
