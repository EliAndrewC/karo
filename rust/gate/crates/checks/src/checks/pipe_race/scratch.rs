// Two forms that leave a shell script's folder empty, so that `$T/karo` is a folder of the machine's root: `local T; T=$(mktemp -d -p "$T")`, whose `local`
// unset the `T` it reads, and a guard suite's own `T=$(mktemp -d)`, which goes on where no folder was made. By the first a suite committed
// its fixture onto develop (2027-01-01, S3724). The second is for `scratch` of `tests/hooks/scratch.sh`, which ends the case.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::pattern;

pub(super) const FIX: &str = "can lose a scratch folder and go on in the real repository (S3724) - `local T; T=...$T...` reads the T that `local` has just unset: take the outer one under another name first; a suite's `T=$(mktemp -d)` goes on where none was made, and one that sources no scratch.sh has the repository open to it when started by its path: put `. \"$(dirname \"${BASH_SOURCE[0]}\")/scratch.sh\"` ahead of its first folder and write `scratch T`, or `scratch -p \"$TOP\" T` for one inside another";

// A declaration, and the names it declares.
static LOCAL: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"(?:^|[\s;{(])(?:local|declare|typeset)\s+([^;&|=$()]+);"));
// A folder made with no look at whether it was.
static BARE: LazyLock<Regex> =
    LazyLock::new(|| pattern(r#"=["']?\$\((?:cd "\$\()?mktemp\b[^)]*\s-[a-z]*d"#));

// Sourcing the helper, which also holds the repository read-only to a suite started by its path.
static SOURCED: LazyLock<Regex> =
    LazyLock::new(|| pattern(r#"(?m)^(?:\.|source) "[^"\n]*(?:"[^"\n]*"[^"\n]*)?/scratch\.sh""#));

// Whether `file` is a guard's suite, in the tree at `root` that holds the helper: a project's tree without tools of its own does not.
pub(super) fn suite(root: &Path, file: &str) -> bool {
    root.join("tests/hooks/scratch.sh").is_file()
        && file
            .strip_prefix("tests/hooks/test-")
            .is_some_and(|name| !name.contains('/') && crate::checks::has_ext(file, "sh"))
}

// The word `text` opens with, to the first space or separator that stands in no quotes and no brackets: an assignment's value.
fn value(text: &str) -> &str {
    let (mut depth, mut quoted) = (0_usize, false);
    for (i, c) in text.char_indices() {
        match c {
            '"' => quoted = !quoted,
            '(' => depth += 1,
            ')' if depth > 0 => depth -= 1,
            ';' | '&' | '|' | ')' | ' ' | '\t' if depth == 0 && !quoted => return &text[..i],
            _ => {}
        }
    }
    text
}

// Whether the line declares a name and then sets it from itself.
fn reads_unset(line: &str) -> bool {
    let found = LOCAL.captures_iter(line).map_while(Result::ok);
    let mut declared = found.filter_map(|c| Some((c.get(0)?, c.get(1)?)));
    declared.any(|(whole, names)| {
        let rest = &line[whole.end()..];
        names
            .as_str()
            .split_whitespace()
            .filter(|n| !n.starts_with('-'))
            .any(|name| {
                let set = pattern(&format!(r"(?:^|[\s;]){name}="));
                let read = pattern(&format!(r"\$(?:{name}\b|\{{{name}\}})"));
                let set = set.find(rest).ok().flatten();
                set.is_some_and(|at| read.is_match(value(&rest[at.end()..])).unwrap_or(false))
            })
    })
}

// The 1-based numbers and text of the lines of a shell text in either form, the second only in a `suite`. A comment is a mention.
pub(super) fn scan(text: &str, suite: bool) -> Vec<(usize, String)> {
    let unsourced = suite && !SOURCED.is_match(text).unwrap_or(false);
    let none = unsourced.then(|| (1, "no line sources scratch.sh".to_owned()));
    let bad = |line: &str| reads_unset(line) || (suite && BARE.is_match(line).unwrap_or(false));
    let lines = text
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim_start().starts_with('#') && bad(line))
        .map(|(i, line)| (i + 1, line.trim().to_owned()));
    none.into_iter().chain(lines).collect()
}
