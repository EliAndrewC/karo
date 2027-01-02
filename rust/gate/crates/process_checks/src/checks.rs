// The four process checks, each one module answering an `Outcome` its caller records (`karo_gate_checks::checks::cli`); the shared
// readers they ask are `karo_gate_tree::checks`'.

use karo_gate_tree::checks::{delta_base, delta_files, git_text, Outcome, MD_SIZE_CAP};
#[cfg(test)]
use karo_gate_tree::checks::{frontmatter, scratch};

pub mod decision_quiz;
pub mod process_coverage;
pub mod process_idents;
pub mod process_self_assessment;

// The check `name` answered, with the name its run is recorded under; `None` where it is none of these four. Each caller of
// `karo_gate_checks::checks::cli` hands it in.
#[must_use]
pub fn asked(name: &str, rest: &[String]) -> Option<(&'static str, Outcome)> {
    Some(match name {
        "process-coverage" => (
            process_coverage::USAGE_LOG_TOOL,
            process_coverage::cli(rest),
        ),
        "process-idents" => (process_idents::USAGE_LOG_TOOL, process_idents::cli(rest)),
        "process-self-assessment" => (
            process_self_assessment::USAGE_LOG_TOOL,
            process_self_assessment::cli(rest),
        ),
        "decision-quiz" => (decision_quiz::USAGE_LOG_TOOL, decision_quiz::cli(rest)),
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
