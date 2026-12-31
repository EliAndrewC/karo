// What a Bash call that runs no booked make target was, told by its program, so that the task time breakdown names every minute
// and none is left as "other". The classes are those that held most of the unbooked minutes when they were measured.
//
// The order is a wait, then a scratch sweep, then a script of one's own, then a hook suite, then the program: a wait's command, or a sweep's, can name programs too, and is
// still a wait or a sweep.

use super::super::events::re;
use fancy_regex::Regex;
use karo_base::make::{invoked, DEFAULT_GOAL};
use std::sync::LazyLock;

// A wait loop, or a `tail` that waits (`--pid` on a process, or a follow of `/dev/null`, which ends by its timeout): it does no work; the time it holds is booked, as blocking, to what it waited on.
pub const WAIT: &str = "wait loops (held open, no work)";
// The main session's wait on a detached page-session queue.
pub const PAGE_WAIT: &str = "wait loops on page sessions (held open, no work)";
// A script of the caller's own, a shell's from a scratch place or any Python file (the project tracks none but saved measurements'): a
// trial, not reading, whatever programs it runs. Python read from the command itself (`-`, `-c`) is mostly an edit, and stays `python3`.
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at
pub const OWN_SCRIPT: &str = "own scripts (a builder's, run by bash, timeout or python3)";
// A hook suite run by hand. It is told with the tests, but is not the category `tests`, whose runs have their steps told apart.
pub const HOOK_SUITE: &str = "tests: hook suites run by hand";
// Every command that names no program of its own class.
const SHELL: &str = "shell reads and file edits";

static WAIT_LOOP: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?:\b(?:until|while)\b[\s\S]*\bsleep\b|(?:^|[;&|(]\s*|\s)sleep\s+\d)"));
static TAIL_WAIT: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?:^|[;&|(]\s*|\s)tail\s+(?:[^\s;&|<>]+\s+)*?(?:--pid[=\s]|(?:-[a-zA-Z0-9]*[fF]|--follow(?:=\w+)?)\s+(?:[^\s;&|<>]+\s+)*?/dev/null(?:$|[\s;&|)]))",
    )
});
// A file of a scratch place: the only places a script of one's own is written to.
const OWN_PLACES: [&str; 3] = ["/tmp/", "/ext/builds/scratch/", "karo-handoffs/"];
static OWN_RUN: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r#"(?:^|[;&|(]\s*|\s)(?:(?:ba)?sh(?:\s+-[abefuvx]+|\s+-o\s+\w+)*|timeout(?:\s+(?:-\S+|\d[\w.]*|[A-Z]+))+)\s+["']?(?:/tmp/|/ext/builds/scratch/|(?:[^\s;&|"']*/)?karo-handoffs/)"#,
    )
});
static PY_RUN: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r#"(?:^|[;&|(]\s*|\b(?:do|then)\s+|\btimeout(?:\s+(?:-\S+|\d[\w.]*|[A-Z]+))+\s+)python3?(?:\s+-[bBdEIOPqRsSuv]+)*\s+["']?[^\s;&|"'<>-][^\s;&|"'<>]*\.py\b"#,
    )
});
static SUITE_RUN: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r#"(?:^|[;&|(]\s*|\s)(?:(?:ba)?sh(?:\s+-[abefuvx]+|\s+-o\s+\w+)*|timeout(?:\s+(?:-\S+|\d[\w.]*|[A-Z]+))+)\s+["']?(?:[^\s;&|"']*/)?tests/hooks/[^\s;&|"']*\.sh"#,
    )
});
static SCRATCH: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?:karo-handoffs/\S*-scratch|/tmp/t\d+[a-z]?)/\S*run\.sh"));
static WORD: LazyLock<Regex> = LazyLock::new(|| {
    let own: String = own_binaries()
        .map(|(name, _)| fancy_regex::escape(name).into_owned() + "|")
        .collect();
    let words = r"karo-gate(?:\.sh)?|python3?|git|curl|wget|pdftotext|pdftoppm|pdfinfo|convert|rsvg-convert";
    re(&format!(r"(?:^|[\s;&|(`{{/])(cargo|{own}{words})\b"))
});

// The project's own binaries that a command may call and what each is booked as: the `<binary> = <what>` lines of its list.
fn own_binaries() -> impl Iterator<Item = (&'static str, &'static str)> {
    let lines = karo_project::here().list_or_own("binaries-booked");
    lines.into_iter().filter_map(|l| l.split_once(" = "))
}

// The class a command's run is booked to when it runs no booked make target, and the label it is listed by in the per-target table.
#[must_use]
pub fn class(command: &str) -> (&'static str, String) {
    // each pattern is asked only of a command that holds the literal it cannot match without, `sleep` or `run.sh`: asked of
    // every command, the two took 9% of the report's instructions
    if command.contains("sleep") && matches!(WAIT_LOOP.is_match(command), Ok(true)) {
        return if command.contains(karo_project::text("{folders.reading-runs}/run-")) {
            (PAGE_WAIT, "a wait loop on a page session".to_owned())
        } else {
            (WAIT, "a wait loop (until/while/sleep)".to_owned())
        };
    }
    if tail_waits(command) {
        return (WAIT, "a wait loop (until/while/sleep)".to_owned());
    }
    if command.contains("run.sh") && matches!(SCRATCH.is_match(command), Ok(true)) {
        return (super::cats::MAPS, "a scratch run.sh sweep".to_owned());
    }
    let own_place = OWN_PLACES.iter().any(|p| command.contains(p))
        && matches!(OWN_RUN.is_match(command), Ok(true));
    if own_place || (command.contains(".py") && matches!(PY_RUN.is_match(command), Ok(true))) {
        return (OWN_SCRIPT, "a script of its own".to_owned());
    }
    if command.contains("tests/hooks/") && matches!(SUITE_RUN.is_match(command), Ok(true)) {
        return (HOOK_SUITE, "a hook suite".to_owned());
    }
    let Ok(Some(c)) = WORD.captures(command) else {
        return (SHELL, "shell (grep, sed, cat, ls, ...)".to_owned());
    };
    let w = c[1].to_owned();
    if let Some((_, what)) = own_binaries().find(|(name, _)| *name == w) {
        return (what, w);
    }
    let cat = match w.as_str() {
        "cargo" => "cargo, called directly",
        "karo-gate" | "karo-gate.sh" => "the gate binary, called directly",
        "python3" | "python" => "python3",
        "git" => "git",
        _ => "fetching and extracting sources",
    };
    (cat, w)
}

// Whether `command` holds a `tail` that only waits.
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at
#[must_use]
pub fn tail_waits(command: &str) -> bool {
    (command.contains("--pid") || command.contains("/dev/null"))
        && command.contains("tail")
        && matches!(TAIL_WAIT.is_match(command), Ok(true))
}

// The make targets whose command's words a report reads, for the task, the tree or the commit they name.
// PROCESS: NONE
const READ: [&str; 4] = ["carry", "land", "builder-tree", "builder-brief"];

// What a report keeps of `command`: the whole of one that runs a target of [`READ`]; of one that runs other targets, their names; and
// for any other the shortest command of the same [`class`], all that is asked of it. The commands of nine days were 226 MB (2026-12-25).
#[must_use]
pub fn kept(command: &str) -> String {
    let mut makes = invoked(command);
    if makes.iter().any(|m| READ.contains(&m.as_str())) {
        return command.to_owned();
    }
    // the default goal is no target of a run (`cats::ran`)
    makes.retain(|m| m != DEFAULT_GOAL);
    if !makes.is_empty() {
        return format!("make {}", makes.join(" "));
    }
    match class(command) {
        (WAIT, _) => "sleep 1".to_owned(),
        (PAGE_WAIT, _) => karo_project::text("sleep 1 # {folders.reading-runs}/run-").to_owned(),
        (super::cats::MAPS, _) => "/tmp/t1/run.sh".to_owned(),
        (OWN_SCRIPT, _) => "bash /tmp/x.sh".to_owned(),
        (HOOK_SUITE, _) => "bash tests/hooks/x.sh".to_owned(),
        (SHELL, _) => String::new(),
        (_, program) => program,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Red if a command cut short were booked to another class than the whole one, or a make run's words were lost.
    #[test]
    fn a_command_is_kept_whole_only_where_its_words_are_read() {
        // Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
        let carry = "cd /c && make docs && make carry FROM=/c/b1";
        assert_eq!(kept(carry), carry);
        let checks = "timeout 170 make docs; karo-gate.sh rust test; make -C /c builder-checks CRATE='a b' 2>&1 | tail";
        let short = kept(checks);
        assert_eq!(short, "make docs rust-test builder-checks");
        assert_eq!(invoked(&short), invoked(checks));
        assert_eq!(kept("cd /c && make"), "");
        let said = "echo 'so we make the plan land'; ";
        for (does, short) in [
            (
                "until grep -q x /d/page-sessions/run-1.log; do sleep 30; done",
                "sleep 1 # page-sessions/run-",
            ),
            ("sleep 400", "sleep 1"),
            (
                ".git/karo-handoffs/T432-scratch/run.sh cutpad",
                "/tmp/t1/run.sh",
            ),
            ("scripts/gates/karo-gate.sh measure x", "karo-gate.sh"),
            ("git -C /c log -3", "git"),
            ("timeout 170 tail --pid=12 -f /dev/null", "sleep 1"),
            ("timeout 590 bash /tmp/532-t38-test.sh", "bash /tmp/x.sh"),
            ("grep -n x y | head", ""),
            (
                "cd /t && timeout 175 python3 -I trial.py a.txt",
                "bash /tmp/x.sh",
            ),
            (
                "timeout 115 bash tests/hooks/test-x.sh; git status",
                "bash tests/hooks/x.sh",
            ),
        ] {
            let whole = format!("{said}{does}");
            assert_eq!(kept(&whole), short);
            assert_eq!(class(short), class(&whole));
        }
    }

    #[test]
    fn each_measured_kind_is_named() {
        // Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
        // the look tells a category by how it opens, and `tests` alone has the steps of a `make` run told apart
        assert!(HOOK_SUITE.starts_with("tests") && HOOK_SUITE != "tests");
        for (cmd, cat, label) in [
            ("POLL_OK='x'; until grep -q '^ALL DONE' /d/.git/page-sessions/run-1.log; do sleep 30; done", PAGE_WAIT, "a wait loop on a page session"),
            ("until [ -s /tmp/t432/cutfoot.tsv ]; do sleep 5; done; echo done", WAIT, "a wait loop (until/while/sleep)"),
            ("sleep 400", WAIT, "a wait loop (until/while/sleep)"),
            ("cd /c && timeout 170 tail --pid=12 -f /dev/null; git log", WAIT, "a wait loop (until/while/sleep)"),
            ("tail -s 5 --pid 12 -f out.log", WAIT, "a wait loop (until/while/sleep)"),
            ("timeout 100 tail -f /dev/null; cat /tmp/s/out", WAIT, "a wait loop (until/while/sleep)"),
            ("cd /c && timeout 60 tail -s 1 -qF /dev/null", WAIT, "a wait loop (until/while/sleep)"),
            ("timeout 60 tail --follow=name /dev/null && ls", WAIT, "a wait loop (until/while/sleep)"),
            // a `/dev/null` written to, or read without following, holds nothing
            ("tail -f x.log > /dev/null", "shell reads and file edits", "shell (grep, sed, cat, ls, ...)"),
            ("tail -n 3 a.log 2>/dev/null; tail -f a.log 2>/dev/null", "shell reads and file edits", "shell (grep, sed, cat, ls, ...)"),
            ("tail -n 3 /dev/null", "shell reads and file edits", "shell (grep, sed, cat, ls, ...)"),
            ("timeout 590 bash /tmp/532-t38-test.sh > /tmp/o 2>&1", OWN_SCRIPT, "a script of its own"),
            ("cd /c && bash -e /ext/builds/scratch/s1/census.sh", OWN_SCRIPT, "a script of its own"),
            ("timeout -k 5 60 /w/.git/karo-handoffs/s1/try.sh", OWN_SCRIPT, "a script of its own"),
            ("cd /t && for q in a b; do timeout 175 python3 -I trial.py $q.json & done; wait", OWN_SCRIPT, "a script of its own"),
            ("cd /t; for v in 1 2; do python3 -u \"/tmp/s/t.py\" $v; done", OWN_SCRIPT, "a script of its own"),
            // Python given in the command itself is an edit or a look, and a file only named is not run
            ("python3 -I -c 'print(1)' x.py", "python3", "python3"),
            ("python3 -I - <<'E'\np='a.py'\nE", "python3", "python3"),
            ("grep -n python3 x.py", "python3", "python3"),
            // the project's own suite is no script of the caller's but a test, and reading one is reading
            ("bash tests/hooks/test-review-gate.sh", HOOK_SUITE, "a hook suite"),
            ("cd /c; for n in 9 13; do timeout 60 bash tests/hooks/test-karo-gate.$n.sh | head; done; git log", HOOK_SUITE, "a hook suite"),
            ("timeout 100 /c/tests/hooks/test-project-tools.sh", HOOK_SUITE, "a hook suite"),
            ("sed -n 1,9p tests/hooks/test-x.sh; bash -n tests/hooks/test-x.sh", "shell reads and file edits", "shell (grep, sed, cat, ls, ...)"),
            ("cat /tmp/x.sh; grep 'tail --pid' /tmp/x.log", "shell reads and file edits", "shell (grep, sed, cat, ls, ...)"),
            ("cd /c && .git/karo-handoffs/T432-scratch/run.sh cutpad > /tmp/x.log", super::super::cats::MAPS, "a scratch run.sh sweep"),
            ("cd /c && cargo test -p x", "cargo, called directly", "cargo"),
            ("target/release/l7r-building-maps hamlet 3", "the hamlet binary (l7r-building-maps)", "l7r-building-maps"),
            ("scripts/gates/karo-gate.sh measure x", "the gate binary, called directly", "karo-gate.sh"),
            ("python3 - <<'EOF'\nprint(1)\nEOF", "python3", "python3"),
            ("git -C /c log -3", "git", "git"),
            ("for i in 1 2; do pdftotext -f $i x.pdf -; done", "fetching and extracting sources", "pdftotext"),
            ("grep -n x y | head", "shell reads and file edits", "shell (grep, sed, cat, ls, ...)"),
            // a target only mentioned is no run of it (`karo_base::make::invoked`): prose in a commit message, a pattern in a
            // grep
            ("git -C /c commit -m \"so we make the plan land\"", "git", "git"),
            ("grep -n 'run make rust-test' Makefile", "shell reads and file edits", "shell (grep, sed, cat, ls, ...)"),
            // a command that holds a pattern's literal and no more is not of its class
            ("grep -n sleep notes.txt", "shell reads and file edits", "shell (grep, sed, cat, ls, ...)"),
            ("cat scripts/run.sh", "shell reads and file edits", "shell (grep, sed, cat, ls, ...)"),
        ] {
            assert_eq!(class(cmd), (cat, label.to_owned()), "{cmd}");
        }
    }
}
