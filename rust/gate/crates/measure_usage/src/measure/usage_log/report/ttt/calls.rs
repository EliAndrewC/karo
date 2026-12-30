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

pub fn kind(call: &Call) -> Kind {
    let on_paper = |s: &str| (s.contains("specs/") || s.contains("docs/")) && !s.contains(".rs");
    let said = call.command.as_str();
    let written = || match said {
        s if s.contains("karo-reports") => Kind::Report,
        s if on_paper(s) => Kind::Plan,
        _ => Kind::Write,
    };
    match call.tool.as_str() {
        "Edit" | "Write" | "NotebookEdit" => return written(),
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
    } else if writes(said) || said.contains("<<") && said.contains("karo-reports") {
        written()
    } else if ["sleep", "until", "while"].iter().any(|w| runs(w)) || program::tail_waits(&bare) {
        Kind::Wait
    } else if ["python3", "bash", "cargo", "timeout"]
        .iter()
        .any(|w| runs(w))
        || targets.iter().any(|t| t != "plan-section")
    {
        Kind::Own
    } else {
        Kind::Read
    }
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
            let own = bare(&call.command);
            let line = own.lines().rfind(|l| !l.trim().is_empty());
            format!("running `{}`", short(line.unwrap_or_default(), 60))
        }
    }
}
