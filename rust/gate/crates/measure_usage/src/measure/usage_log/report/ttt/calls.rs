// WHAT A TOOL CALL WAS FOR, for `make ttt`: read from its command by rule.

use super::super::super::super::shared::program;
use super::super::super::read::Call;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    // In the order a stretch of several calls at once is named by.
    HandIn,
    Check,
    File,
    Plan,
    Write,
    Report,
    Review,
    Own,
    Wait,
    Read,
}

// The seconds past which a command that writes files is told by what else it ran: no edit takes them.
// PROCESS: GUESS (48 Edit and Write calls of 2026-12-29 took 0.2 s at the middle, one more than 30 s; S3017)
const EDIT_S: f64 = 5.0;

// What a command does beside its run: looks, small moves of files, and the shell's own words.
const SMALL: [&str; 40] = [
    "cd", "echo", "printf", "cat", "sed", "awk", "grep", "head", "tail", "cut", "sort", "uniq",
    "wc", "ls", "ps", "pgrep", "fuser", "mkdir", "cp", "mv", "rm", "chmod", "touch", "date",
    "uptime", "diff", "git", "export", "set", "sleep", "true", "for", "done", "if", "fi", "kill",
    "pkill", "xargs", "time", "exit",
];

const CHECKS: [&str; 8] = [
    "builder-checks",
    "crate-checks",
    "rust-test",
    "hooks-test",
    "guard-messages",
    "static",
    "quick",
    "doc-checks",
];

impl Kind {
    pub fn title(self) -> &'static str {
        match self {
            Self::HandIn => "handing in",
            Self::Check => "check run",
            Self::File => "filing other tasks",
            Self::Plan => "writing up the change",
            Self::Write => "writing the change",
            Self::Report => "the report and the final message",
            Self::Review => "the plan review",
            Self::Own => "commands of its own",
            Self::Wait => "only waiting",
            Self::Read => "reading the task and the code",
        }
    }
}

// `command` without the texts it hands a program: the lines from a `<<` to its end word.
pub fn bare(command: &str) -> String {
    let mut out = Vec::new();
    let mut end: Option<String> = None;
    for line in command.lines() {
        if let Some(word) = &end {
            if line.trim() == word {
                end = None;
            }
            continue;
        }
        out.push(line);
        let mark = line.split_once("<<").filter(|(_, r)| !r.starts_with('<'));
        end = mark.and_then(|(_, rest)| {
            let word = rest.trim_start_matches('-').split_whitespace().next()?;
            Some(word.trim_matches(['\'', '"']).to_owned())
        });
    }
    out.join("\n")
}

// Every make target `command` asks.
pub fn targets(command: &str) -> Vec<String> {
    let bare = bare(command);
    let breaks = |c: char| c.is_whitespace() || ";&|()`\"".contains(c);
    let mut words = bare.split(breaks).filter(|w| !w.is_empty());
    let mut out: Vec<String> = Vec::new();
    while let Some(word) = words.next() {
        if word != "make" {
            continue;
        }
        let target = words.find(|w| !w.starts_with('-') && !w.contains('='));
        let target = target.filter(|t| t.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'));
        out.extend(target.map(str::to_owned).filter(|t| !out.contains(t)));
    }
    out
}

// Whether `command` writes a file that is not a scratch one.
pub fn writes(command: &str) -> bool {
    let bare = bare(command);
    let to_file = |rest: &str| {
        let to = rest.trim_start_matches('>').trim_start();
        !to.is_empty() && !to.starts_with(['&', '/']) && !to.starts_with("$(")
    };
    ["sed -i", "git mv", "git apply", "git checkout"]
        .iter()
        .any(|w| bare.contains(w))
        || command.contains(".write(")
        || command.contains("<<") && bare.split("cat >").skip(1).any(to_file)
}

// Whether `call` is one of the edit tools.
pub fn edits(call: &Call) -> bool {
    ["Edit", "Write", "NotebookEdit"].contains(&call.tool.as_str())
}

// Whether `call`, a command that writes files, took longer than an edit does, and so was at something else.
fn ran_on(call: &Call) -> bool {
    call.t1.is_some_and(|end| end - call.t0 > EDIT_S)
}

// The calls that the seconds of `calls`, made side by side, went on: an edit beside a longer one is none of them.
pub fn main_ones(calls: &[Call]) -> Vec<&Call> {
    let longer = |c: &&Call| !edits(c) && ran_on(c);
    let any = calls.iter().any(|c| longer(&c));
    calls.iter().filter(|c| !any || !edits(c)).collect()
}

pub fn kind(call: &Call) -> Kind {
    let on_paper = |s: &str| (s.contains("specs/") || s.contains("docs/")) && !s.contains(".rs");
    let said = call.command.as_str();
    let written = || match said {
        s if s.contains("karo-reports") => Kind::Report,
        s if on_paper(s) => Kind::Plan,
        _ => Kind::Write,
    };
    match call.tool.as_str() {
        _ if edits(call) => return written(),
        "Agent" | "Task" | "SendMessage" => return Kind::Review,
        "Bash" => {}
        _ => return Kind::Read,
    }
    let targets = targets(said);
    let asks = |names: &[&str]| targets.iter().any(|t| names.contains(&t.as_str()));
    let bare = bare(said);
    let runs = |word: &str| {
        let parts = bare.split(['\n', ';', '&', '|']);
        let mut first = parts.filter_map(|p| p.split_whitespace().find(|w| !w.contains('=')));
        first.any(|w| w == word)
    };
    let wrote = writes(said) || said.contains("<<") && said.contains("karo-reports");
    if asks(&["builder-done"]) {
        Kind::HandIn
    } else if asks(&CHECKS) {
        Kind::Check
    } else if asks(&["task-add"]) {
        Kind::File
    } else if asks(&["decide", "plan-delta"]) {
        Kind::Plan
    } else if asks(&["wait-reply"]) {
        Kind::Review
    } else if wrote && !ran_on(call) {
        written()
    } else if waits_on_its_own(&bare) {
        Kind::Own
    } else if ["sleep", "until", "while"].iter().any(|w| runs(w)) || program::tail_waits(&bare) {
        Kind::Wait
    } else if ["python3", "bash", "cargo", "timeout"]
        .iter()
        .any(|w| runs(w))
        || targets.iter().any(|t| t != "plan-section")
        || wrote
    {
        Kind::Own
    } else {
        Kind::Read
    }
}

// Whether a command waits for what it started itself, so that its seconds are that run's.
fn waits_on_its_own(bare: &str) -> bool {
    bare.contains("--pid=$!") || bare.contains("wait $!")
}

// The commands of `bare`, apart where the shell parts them: nothing inside quotes does.
fn parts(bare: &str) -> Vec<String> {
    let (mut out, mut quote) = (vec![String::new()], None);
    for c in bare.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            None if c == '"' || c == '\'' => quote = Some(c),
            None if "\n;&|".contains(c) => {
                out.push(String::new());
                continue;
            }
            _ => {}
        }
        if let Some(last) = out.last_mut() {
            last.push(c);
        }
    }
    out
}

// The part of the command `bare` that its seconds went on: the first that is more than a look or a small move of files, one that reads
// its program from the command itself (an edit, mostly) only where there is no other; else its last line.
fn main_part(bare: &str) -> String {
    let whole = bare.replace("2>&1", "").replace("&>", ">");
    let parts = parts(&whole);
    let parts = parts.iter().map(|p| {
        let p = p.trim().trim_start_matches(['(', '{', ' ']);
        p.trim_start_matches("do ").trim_start_matches("then ")
    });
    let runs = parts.filter(|p| {
        let first = p.split_whitespace().find(|w| !w.contains('='));
        first.is_some_and(|w| !SMALL.contains(&w) && !w.starts_with(['#', ')', '}']))
    });
    let runs: Vec<&str> = runs.collect();
    let main = runs.iter().find(|p| !p.contains("<<")).or(runs.first());
    let last = || bare.lines().rfind(|l| !l.trim().is_empty());
    main.copied().or_else(last).unwrap_or_default().to_owned()
}

// The first `n` letters of a command's own line, on one line.
pub fn short(command: &str, n: usize) -> String {
    let line: Vec<&str> = command.split_whitespace().collect();
    let line = line.join(" ").replace('`', "'");
    if line.chars().count() <= n {
        return line;
    }
    let cut: String = line.chars().take(n).collect();
    format!("{cut}...")
}

// The seconds of `call` that no step tells, by what it ran.
pub fn told(call: &Call) -> String {
    let made = targets(&call.command);
    match (call.tool.as_str(), kind(call)) {
        ("Agent" | "Task" | "SendMessage", _) => "starting the reviewer".to_owned(),
        (_, _) if made.iter().any(|t| t == "wait-reply") => {
            "waiting for the plan review".to_owned()
        }
        (_, _) if !made.is_empty() => {
            let each: Vec<String> = made.iter().map(|t| format!("`make {t}`")).collect();
            format!("{}, which logs no step", each.join(" and "))
        }
        (_, Kind::Read) => "reading and searching".to_owned(),
        (_, Kind::Write | Kind::Plan | Kind::Report) => "saving the edits".to_owned(),
        (_, Kind::Wait) => "sleeping till something else ended".to_owned(),
        _ => {
            let main = main_part(&bare(&call.command));
            if main.contains("<<") {
                "running a program written out in the command".to_owned()
            } else {
                format!("running `{}`", short(&main, 60))
            }
        }
    }
}
