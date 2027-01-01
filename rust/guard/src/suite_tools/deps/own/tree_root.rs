// PROCESS: HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier
// PROCESS: HOOK_SUITES_RUN_BY_CHANGE.doubt_runs_it
// What a suite reads of the TREE IT STANDS IN, by the tree's root. A name in a file's code is a dependency (`deps.rs`), and nearly every
// suite reaches the name `Makefile`: it writes one into a fixture, or a shell library it runs under names it. The Makefile names its
// pieces, and their recipes name most scripts, so one edited recipe chose some thirty suites at each promotion (535 T01). At this tier a
// suite is held to the Makefile, and to what is reached through it alone, only where a file of `tests/hooks/` it runs
//
// - names it by the root: `$ROOT/Makefile`, `$ROOT/scripts/make`, or `$ROOT/scripts` whole; or
// - does what is not followed here, and so may read it: hands the root on whole (`make -C "$ROOT"`, `cd "$ROOT"`), names a folder of
//   `scripts/`, as a copy of it does (`Tree::pick_deps` asks which are folders), starts a file of its own directory by a computed name
//   (`"$HERE/$g.sh"`), or has the gate check the tree it stands in (`karo-gate.sh check x`, no `--root`).
//
// The root is `<this directory>/../..`, `${here%/tests/hooks}`, `git rev-parse --show-toplevel`, or a variable set to one of these. A USE
// of it not known here counts as the root handed on; a ROOT found in another way is not seen. On 2026-12-31 one file of `tests/hooks/`
// had such a root, `AT=$PWD` in `test-make-only-hooks.sh`, a reader by its other forms. A helper's function given the root is judged by
// its own body, with `$1` for the root, or the name it keeps that under (`makefile.sh`'s `names_in_tests` reads one other file). A file named by the root chooses the
// suite too (`$ROOT/.settings/project/names.toml`), as `deps.rs` has it for one named by `$HERE/../..`.
//
// The key validation goes by (`deps --keys`) holds the Makefile wherever the name stands in the code, whichever tree's it is. Both it and
// this tier also hold a suite that never names it but may start a make on the tree's own (`runs_make`; 535 T17).

use std::borrow::Borrow;
use std::sync::LazyLock;

use fancy_regex::Regex;

use crate::suite_tools::deps::{found, re};

// The tests' own directory, as a suite writes it, two up from which is the root.
const UP_TWO: &str =
    r#"(?:\$\{?HERE\}?|\$\(dirname [^()]*\)|\$\{BASH_SOURCE\[0\]%/\*\})"?/\.\./\.\."#;
// The end of `${here%/tests/hooks}`, the root by taking that directory off a path, as `guard-cases.sh` has it.
const TAKEN_OFF: &str = r"%%?/tests/hooks(?:/\*)?\}";
// What may follow the root where one file under it is meant: neither the Makefile, its pieces, nor `scripts` whole.
const ONE_FILE: &str = r#"\}?"?/(?!Makefile|scripts/make\b|scripts/?\.?(?:[^\w/.]|$))\.?\w"#;

// `$(cd <root> && pwd)`, the root made absolute.
static MADE_ABSOLUTE: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r#"\$\(cd "?(?P<root>{UP_TWO})"? && pwd(?: -P)?\)"#
    ))
});
// A variable set to the root and to nothing after it.
static SET: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r#"\b(?P<name>[A-Za-z_]\w*)="?(?:{UP_TWO}|\$\{{\w+(?:\[0\])?{TAKEN_OFF}|\$\(git rev-parse --show-toplevel\))"?(?=[\s;]|$)"#
    ))
});
static FUNCTION: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^(?P<name>\w+)\(\) *\{(?P<body>(?:.*\}$|[\s\S]*?^\}))"));
static KEPT_FIRST: LazyLock<Regex> =
    LazyLock::new(|| re(r#"\b(?P<name>[A-Za-z_]\w*)="?\$\{?1\}?"?; *shift(?=[\s;]|$)"#));
pub(super) static COMPUTED_NAME: LazyLock<Regex> = LazyLock::new(|| re(r"\$\{?HERE\}?/\$"));
static MAKE: LazyLock<Regex> = LazyLock::new(|| re(r"(?<![\w./-])make(?=\s)"));
pub(super) static GATE_SET: LazyLock<Regex> =
    LazyLock::new(|| re(r#"(?m)\b(?P<name>[A-Za-z_]\w*)="?[^\s"]*/karo-gate\.sh"?(?=[\s;]|$)"#));

// A variable's use, by its name.
fn use_of(c: &fancy_regex::Captures) -> String {
    format!(r"\$(?:{0}\b|\{{{0}\b)", &c["name"])
}

// The uses in `code` of each variable that `set` finds set there.
pub(super) fn uses(set: &Regex, code: &str) -> Vec<String> {
    let sets = set.captures_iter(code).map_while(Result::ok);
    sets.map(|c| use_of(&c)).collect()
}

// `code` names the Makefile by a root that `root`, a pattern, matches, or hands that root on whole.
fn reaches(code: &str, root: &str) -> bool {
    found(&re(&format!("(?:{root})(?!{ONE_FILE})")), code)
}

// Whether a helper's `body` reads the Makefile by its first argument, or hands that on whole: by `$1`, or by the name it is kept under once
// shifted off, after which `$1` and `$@` are the others.
fn hands_on(body: &str) -> bool {
    const FIRST: &str = r"\$\{?[1@*]";
    match KEPT_FIRST.captures(body).ok().flatten() {
        Some(kept) => {
            let at = kept.get(0).map_or(0..0, |m| m.range());
            reaches(&body[..at.start], FIRST) || reaches(&body[at.end..], &use_of(&kept))
        }
        None => reaches(body, FIRST),
    }
}

// What the files of `tests/hooks/` that a suite runs read of the tree they stand in: whether it may be the Makefile, and the paths named.
pub(in crate::suite_tools::deps) fn reads<S: Borrow<str>>(codes: &[S]) -> (bool, Vec<String>) {
    let whole = MADE_ABSOLUTE
        .replace_all(&codes.join("\n"), "$root")
        .into_owned();
    let mut roots = uses(&SET, &whole);
    roots.extend([r"/\.\./\.\.", TAKEN_OFF, "--show-toplevel"].map(str::to_owned));
    let root = roots.join("|");
    let named = re(&format!(r#"(?:{root})\}}?"?/(?P<path>[\w.][\w./-]*)"#))
        .captures_iter(&whole)
        .map_while(Result::ok)
        .map(|c| c["path"].trim_end_matches(['/', '.']).to_owned())
        .collect();
    let mut left = SET.replace_all(&whole, "").into_owned();
    for f in FUNCTION.captures_iter(&whole).map_while(Result::ok) {
        if !hands_on(&f["body"]) {
            let given = format!(r#"\b{}\s+"?(?:{UP_TWO}|{root})\}}?"?(?=\s)"#, &f["name"]);
            left = re(&given).replace_all(&left, "").into_owned();
        }
    }
    let mut gates = uses(&GATE_SET, &whole);
    gates.push(r"/karo-gate\.sh".to_owned());
    let checked = re(&format!(
        r#"(?m)^(?!.*(?:--root|\bcd )).*(?:{})\}}?"? check "#,
        gates.join("|")
    ));
    let may = reaches(&left, &root) || found(&COMPUTED_NAME, &whole) || found(&checked, &whole);
    (may, named)
}

// Whether a suite of these `codes` may start a make on the tree it stands in, so that it reads the Makefile with no name of it written: it
// has the word `make`, and may read the tree's own (`reads`). Which directory that make runs in is not followed.
pub(in crate::suite_tools::deps) fn runs_make<S: Borrow<str>>(codes: &[S]) -> bool {
    let has = |word: &str| codes.iter().any(|c| c.borrow().contains(word));
    // `reads` is slow, and with none of the root's forms written there is no root to hand on
    let rooted = ["/../..", "/tests/hooks", "--show-toplevel"]
        .map(has)
        .contains(&true);
    rooted && codes.iter().any(|c| found(&MAKE, c.borrow())) && reads(codes).0
}

#[cfg(test)]
mod tests;
