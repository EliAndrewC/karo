// The failed tests of a run of a project's tests, by package and name, and the packages red in them, read from the one form in which every
// listed command answers (`karo_project::answer`), whatever its language. The correctness tier promotes a batch where every failure passed
// when it was asked once more (`rust/gate/crates/lane_tier/src/snapshot/asked.rs`), so nothing may be missed here: an output is read whole or
// not at all. A package that did not build, a run that died and a red whose tests are not all named each answer `broke`, and one cut short
// has no whole answer.

use karo_project::answer::{read, Answer, End};

use super::plain;

// The steps that run tests, as `build.toml` names them.
const TESTS: [&str; 2] = ["test", "test-changed"];
// The steps whose red is reported and holds no batch (the correctness tier's `REPORTED_STEPS`), so none of the failures.
const LINT: [&str; 2] = ["lint", "lint-fix"];

// A failed test: its package's directory and its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failed {
    pub dir: String,
    pub name: String,
}

// Whether `a` answers for a run of tests.
#[must_use]
pub fn of_tests(a: &Answer) -> bool {
    TESTS.contains(&a.step.as_str())
}

// The failed tests of `output`; none where it cannot be read whole (the module's doc), or something else than a named test is red.
#[must_use]
pub fn failed(output: &str) -> Option<Vec<Failed>> {
    let mut all = Vec::new();
    for a in read(&plain(output))? {
        let (tests, end) = (of_tests(&a), a.end);
        match end {
            End::Failed(names) if tests => all.extend(names.into_iter().map(|name| Failed {
                dir: a.package.clone(),
                name,
            })),
            End::Failed(_) | End::Broke if !LINT.contains(&a.step.as_str()) => return None,
            _ => {}
        }
    }
    (!all.is_empty()).then_some(all)
}

// The failed tests that `output` names, whatever else is red in it.
#[must_use]
pub fn named(output: &str) -> Vec<Failed> {
    let mut all = Vec::new();
    for a in read(&plain(output)).unwrap_or_default() {
        let tests = of_tests(&a);
        if let End::Failed(names) = a.end {
            all.extend(names.into_iter().filter(|_| tests).map(|name| Failed {
                dir: a.package.clone(),
                name,
            }));
        }
    }
    all
}

// The packages that `output` answers red for in their tests, each once.
#[must_use]
pub fn red(output: &str) -> Vec<String> {
    let all = read(&plain(output)).unwrap_or_default().into_iter();
    all.filter(|a| of_tests(a) && matches!(a.end, End::Failed(_) | End::Broke))
        .map(|a| a.package)
        .collect()
}

// The packages that `output` answers red for in another step than its tests, each with the step as a red unit names it ([`super::STEPS`]), of
// the steps that `other` says another program than the Rust runner does: that runner's reds are its Phase lines'.
#[must_use]
pub fn red_steps(output: &str, other: impl Fn(&str) -> bool) -> Vec<(String, &'static str)> {
    let all = read(output).unwrap_or_default().into_iter();
    all.filter(|a| matches!(a.end, End::Failed(_) | End::Broke))
        .filter_map(|a| {
            let unit = match a.step.as_str() {
                "lint" | "lint-fix" => "lint",
                "format" => "format",
                "compile" => "build",
                "coverage" => "cover-run",
                _ => return None,
            };
            other(&a.step).then_some((a.package, unit))
        })
        .collect()
}

#[cfg(test)]
mod tests;
