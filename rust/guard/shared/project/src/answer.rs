// The one form in which a command that a project lists in `[commands]` of its `build.toml` answers, whatever its language: for each package
// the step and how it ended, with the names of the tests that failed. A runner with words of its own prints these lines after them, as the
// Rust runner does, or a small wrapper does it for it:
//
//     answer: <step> passed<tab><package><tab><package>...
//     answer: <step> part<tab><package>...
//     answer: <step> not-run<tab><package>...
//     answer: <step> failed<tab><package><tab><failed test>...
//     answer: <step> broke<tab><package>
//     answer: <step> done <how many packages the lines above name>
//
// `part` is a run of some of a package's tests, all of which passed: no green of the package. `broke` is a red whose failed tests are not all named: a package that did not build, a run cut short. The last line closes the answer, so
// that one cut off is no answer ([`read`]). A run of two steps prints two answers.

use std::fmt::Write as _;

// What opens each line.
const LEAD: &str = "answer: ";

// How a step ended for a package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    Passed,
    // the tests asked for passed, and they are not all of the package's
    Part,
    // it was not run, as where the project lists no command for it
    NotRun,
    // the names of its failed tests, every one
    Failed(Vec<String>),
    // red, its failed tests not all known
    Broke,
}

// What a step answers for a package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub step: String,
    // the package's folder, from the tree's top
    pub package: String,
    pub end: End,
}

// The answer of `step`, by package, in the one form. A red with no test named is `broke`.
#[must_use]
pub fn told(step: &str, ends: &[(String, End)]) -> String {
    let mut text = String::new();
    for (word, end) in [
        ("passed", End::Passed),
        ("part", End::Part),
        ("not-run", End::NotRun),
    ] {
        let those: Vec<&str> = ends
            .iter()
            .filter(|(_, e)| *e == end)
            .map(|(p, _)| p.as_str())
            .collect();
        if !those.is_empty() {
            let _ = writeln!(text, "{LEAD}{step} {word}\t{}", those.join("\t"));
        }
    }
    for (package, end) in ends {
        let _ = match end {
            End::Failed(tests) if !tests.is_empty() => {
                writeln!(text, "{LEAD}{step} failed\t{package}\t{}", tests.join("\t"))
            }
            End::Failed(_) | End::Broke => writeln!(text, "{LEAD}{step} broke\t{package}"),
            End::Passed | End::Part | End::NotRun => Ok(()),
        };
    }
    let _ = writeln!(text, "{LEAD}{step} done {}", ends.len());
    text
}

// The answers that a command's `output` holds; none where it holds none, or one that is not whole: a line not of the form, a step not closed,
// or closed with another count.
#[must_use]
pub fn read(output: &str) -> Option<Vec<Answer>> {
    let (mut all, mut open, mut closed) = (Vec::new(), Vec::new(), false);
    for line in output.lines().filter_map(|l| l.strip_prefix(LEAD)) {
        if let Some((step, count)) = line.split_once(" done ") {
            let own = open.iter().all(|a: &Answer| a.step == step);
            if !own || count.parse() != Ok(open.len()) {
                return None;
            }
            all.append(&mut open);
            closed = true;
            continue;
        }
        let mut parts = line.split('\t');
        let (step, word) = parts.next()?.split_once(' ')?;
        let mut names: Vec<String> = parts.map(str::to_owned).collect();
        let end = match word {
            "passed" => End::Passed,
            "part" => End::Part,
            "not-run" => End::NotRun,
            "broke" => End::Broke,
            "failed" if names.len() > 1 => End::Failed(names.split_off(1)),
            _ => return None,
        };
        open.extend(names.into_iter().map(|package| Answer {
            step: step.to_owned(),
            package,
            end: end.clone(),
        }));
    }
    (closed && open.is_empty()).then_some(all)
}

#[cfg(test)]
mod tests;
