// The checks the gate runs over text: `karo-gate check <name> ...`. Each check is one module and its run is recorded; `needs`,
// `listed` and `agent-models` are no checks of their own, and record none here.
//
// A name that is none of these is the project's own, by its line in `.settings/project/checks.toml`: its program is started with the words
// given, its run is recorded as any other, and its answer is handed on whole (`own_program.rs`).

use std::path::Path;

pub use karo_gate_tree::checks::*;

// The process checks are a crate of their own (`karo_gate_process_checks`), and are asked by name here as every other check is.
use karo_gate_process_checks::checks::{
    decision_quiz, process_coverage, process_idents, process_self_assessment,
};

mod audit_register;
pub use audit_register::TOLD as REGISTER_TOLD;
pub mod builder_steps;
mod comment_form;
mod conflict;
mod coverage_marks;
mod documents;
mod file_scale;
mod gm_attributions;
mod guard_deps;
mod house_style_delta;
mod ledger_readers;
mod main_refs;
mod make_lists;
mod marks;
mod md_size;
mod measurement_doc;
mod merge_rules;
mod named_root;
mod own_program;
mod pipe_race;
mod procedures;
mod removed_targets;
mod run_plausible;
mod rust_tooling;
mod spec_figures;
mod spec_lint;
mod spec_paths;
mod spec_rows;
mod stale_dirs;
mod tool_signals;
mod tree_scans;

use named_root::named_root;
pub use spec_lint::introduced;
pub use spec_rows::{brought as spec_rows_brought, NAMES as SPEC_ROWS_NAMES};

// The checks and tree scans that read the Rust source of the tree they are asked of, by the names they are asked by. Each runs for a project
// that lists Rust as code (`build.toml`, F532.T58); in any other there is nothing for it to read, and several would refuse that.
const RUST_SOURCE: &[&str] = &[
    "agent-waves",
    "claude-md-quotes",
    "comment-form",
    "constant-tiers",
    "coverage-marks",
    "derived-quick",
    "escape-records",
    "feature-sets",
    "guard-deps",
    "ledger-readers",
    "main-refs",
    "measurement-doc",
    "outside-sets",
    "own-program",
    "regex-scans",
    "rust-readers",
    "rust-tooling",
    "task-readers",
    "tool-signals",
    "tree-paths",
];

// Whether the check or scan `name` has nothing to ask of the tree at `root`.
fn without_rust(name: &str, root: &Path) -> bool {
    RUST_SOURCE.contains(&name) && !karo_project::build::lists_rust(root)
}

// Whether the tree at `root` is the tools' own: the one that holds the source of these scans.
fn tools_tree(root: &Path) -> bool {
    root.join("rust/gate/crates/checks/src/checks").is_dir()
}

// Whether the tree scan `name` asks for the tools' own documents and records and the project at `root` has none of what it reads. The
// tools' own tree is asked every one, so that a file it loses is still said.
fn without_what_it_reads(name: &str, root: &Path) -> bool {
    let has = |file: &str| root.join(file).is_file();
    let lacking = match name {
        "agent-models" => !has(".settings/agent-models.json"),
        "docs-mechanism" => !has("docs/instructions/main-session.md"),
        // dry-run-floor: the floor is tried on the two dry runs in the tools' own run records, which no other project holds.
        // escape-records: its lists and floors are of the tools' records, and a record it looks for may stand in the tools' code, which no other holds
        "dry-run-floor" | "escape-records" => true,
        "agent-waves" => !has("rust/guard/session/src/guards/workflow_hooks.rs"),
        "derived-quick" => !has("rust/gate/crates/measure/src/preflight.rs"),
        "measurement-doc" => !root.join("rust/gate/crates/measure").is_dir(),
        "own-program" => !has(documents::own_program::HOME),
        "rust-readers" => !has("tests/hooks/test-make-only-hooks.sh"),
        "one-root-claude-md" => !std::fs::read_to_string(root.join(".claude/settings.json"))
            .is_ok_and(|text| text.contains("\"claudeMdExcludes\"")),
        _ => false,
    };
    lacking && !tools_tree(root)
}

// What the `agent-models` scan of `make static` says of the tree at `root`, for a filing that puts agents' tiers onto `develop` unrun.
#[must_use]
pub fn agent_tiers(root: &Path) -> Vec<String> {
    documents::agent_models::scan(root)
}

// What a thread of a check gave: a thread that panicked fails the check, since what it held would go unread.
fn joined<T>(thread: std::thread::Result<T>) -> T {
    thread.unwrap_or_else(|e| std::panic::resume_unwind(e))
}

// `text` with each match of `pattern` overwritten by as many spaces as it has characters.
fn blank_matches(pattern: &fancy_regex::Regex, text: &str) -> String {
    pattern
        .replace_all(text, |c: &fancy_regex::Captures<'_>| {
            " ".repeat(c[0].chars().count())
        })
        .into_owned()
}

// A builder's check timed: its `Phase` line, `check:<name>`, so that what every builder pays for it can be read by the day
// (`builder_steps.rs`), with the processor seconds it and the git it asked used (`cpu`), since its time by the clock is mostly how busy
// the machine was. A check asked by anything else writes none.
fn timed(root: &Path, name: &str, times: (std::time::SystemTime, Option<f64>), code: i32) {
    let goal = karo_base::make::outermost_goal(Path::new("/proc"), std::process::id());
    timed_under(goal, root, name, times, code);
}

// [`timed`] under the outermost make goal `goal`.
fn timed_under(
    goal: Option<String>,
    root: &Path,
    name: &str,
    (began, cpu): (std::time::SystemTime, Option<f64>),
    code: i32,
) {
    if let Some(make) = goal.filter(|g| karo_lane_facts::call_time::MAKES.contains(&g.as_str())) {
        line(
            &karo_text::env::Rooted::process(root),
            (&make, name),
            (began, cpu),
            code,
        );
    }
}

fn line(
    root: &karo_text::env::Rooted,
    (make, name): (&str, &str),
    (began, cpu): (std::time::SystemTime, Option<f64>),
    code: i32,
) {
    use karo_event_log::guards::event_log_hooks::{append_row_with, phase_row};
    let span = (began, std::time::SystemTime::now());
    let mut row = phase_row("check", &format!("check:{name}"), span, code, make, root);
    row.extend(cpu.map(|s| ("cpu".to_owned(), serde_json::Value::from(s))));
    let _ = append_row_with(root, None, row, root.reader());
}

// `karo-gate check <name> [args]`.
pub fn cli(args: &[String], root: &Path) -> crate::Reply {
    let rest = args.get(1..).unwrap_or(&[]);
    let asked = args.first().map_or("", String::as_str);
    // the tree the check is asked of: the one its words name, else the one the command works in
    let named = rest.last().map(Path::new).filter(|p| p.is_dir());
    if without_rust(asked, named.unwrap_or(root)) {
        let stdout = format!("check {asked}: not run - this project lists no Rust\n");
        return crate::Reply {
            stdout,
            stderr: String::new(),
            code: 0,
        };
    }
    let began = karo_event_log::guards::event_log_hooks::began();
    let spending = karo_os::cpu::began();
    let own;
    #[rustfmt::skip] // an arm a line
    let (tool, outcome) = match args.first().map(String::as_str) {
        Some("file-scale") => (file_scale::USAGE_LOG_TOOL, file_scale::cli(rest)),
        Some("stale-dirs") => (stale_dirs::USAGE_LOG_TOOL, stale_dirs::cli(rest)),
        Some("md-size") => (md_size::USAGE_LOG_TOOL, md_size::cli(rest, root)),
        Some("rust-tooling") => (rust_tooling::USAGE_LOG_TOOL, rust_tooling::cli(rest, root)),
        Some("audit-register") => (audit_register::USAGE_LOG_TOOL, audit_register::cli(rest, root)),
        Some("guard-deps") => (guard_deps::USAGE_LOG_TOOL, guard_deps::cli(rest, root)),
        Some("coverage-marks") => (coverage_marks::USAGE_LOG_TOOL, coverage_marks::cli(rest, root)),
        Some("house-style-delta") => (house_style_delta::USAGE_LOG_TOOL, house_style_delta::cli(rest)),
        Some("comment-form") => (comment_form::USAGE_LOG_TOOL, comment_form::cli(rest)),
        Some("ledger-readers") => (ledger_readers::USAGE_LOG_TOOL, ledger_readers::cli(rest, root)),
        Some("measurement-doc") => (measurement_doc::USAGE_LOG_TOOL, measurement_doc::cli(rest, measurement_doc::NAMED)),
        Some("conflict") => (conflict::USAGE_LOG_TOOL, conflict::cli(rest)),
        Some("spec-lint") => (spec_lint::USAGE_LOG_TOOL, spec_lint::cli(rest)),
        Some("spec-paths") => (spec_paths::USAGE_LOG_TOOL, spec_paths::cli(rest)),
        Some("run-plausible") => (run_plausible::USAGE_LOG_TOOL, run_plausible::cli(rest, root, &std::env::var("MAKEFLAGS").unwrap_or_default())),
        Some("tool-signals") => (tool_signals::USAGE_LOG_TOOL, tool_signals::cli(rest, root)),
        Some("feature-sets") => (guard_deps::feature_sets::USAGE_LOG_TOOL, guard_deps::feature_sets::cli(rest)),
        Some("make-lists") => (make_lists::USAGE_LOG_TOOL, make_lists::cli(rest)),
        Some("merge-rules") => (merge_rules::USAGE_LOG_TOOL, merge_rules::cli(rest)),
        Some("tree-scans") => (tree_scans::USAGE_LOG_TOOL, tree_scans::cli(rest, root)),
        Some("pipe-race") => (pipe_race::USAGE_LOG_TOOL, pipe_race::cli(rest, root)),
        Some("gm-attributions") => (gm_attributions::USAGE_LOG_TOOL, gm_attributions::cli(rest)),
        Some("process-coverage") => (process_coverage::USAGE_LOG_TOOL, process_coverage::cli(rest)),
        Some("process-idents") => (process_idents::USAGE_LOG_TOOL, process_idents::cli(rest)),
        Some("process-self-assessment") => (process_self_assessment::USAGE_LOG_TOOL, process_self_assessment::cli(rest)),
        Some("builder-steps") => (builder_steps::USAGE_LOG_TOOL, builder_steps::cli(rest)),
        Some("procedures") => (procedures::USAGE_LOG_TOOL, procedures::cli(rest)),
        Some("decision-quiz") => (decision_quiz::USAGE_LOG_TOOL, decision_quiz::cli(rest)),
        // the agents' models listed, and one set (`make agent-model`)
        Some("agent-models") => return documents::agent_models::set::cli(rest, root, &karo_gate_core::record::repo::utc_now()[..10]),
        Some("needs") => {
            let code = needs(rest.first().map_or("", String::as_str), root);
            return crate::Reply { stdout: String::new(), stderr: String::new(), code };
        }
        Some("listed") => return own_program::listed(root, rest),
        name => match own_program::answered(root, name, rest) {
            Ok((recorded, outcome)) => {
                own = recorded;
                (own.as_str(), outcome)
            }
            Err(no_answer) => return no_answer,
        },
    };
    timed(
        root,
        args.first().map_or("", String::as_str),
        (began, karo_os::cpu::since(spending)),
        outcome.code,
    );
    crate::stamp::record_for(
        root,
        tool,
        if outcome.code == 0 {
            "passed"
        } else {
            "refused"
        },
    );
    crate::Reply {
        stdout: outcome.stdout,
        stderr: outcome.stderr,
        code: outcome.code,
    }
}

#[cfg(test)]
mod tests;
