// WHAT A TOOL CALL WAS FOR, for `make ttt`: read from its command by rule.

use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap};

use super::super::super::super::shared::program;
use super::super::super::read::Call;
use super::script;
use super::words::{put, said};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    // In the order a stretch of several calls at once is named by.
    HandIn,
    Check,
    Onto,
    File,
    Plan,
    Write,
    Report,
    Review,
    Own,
    Wait,
    Read,
    // What came before the builder's first word, of no call (`brief.rs`): its brief, its start, and the two where no log tells them apart.
    Brief,
    Start,
    Ready,
}

// The seconds past which a command that writes files is told by what else it ran: no edit takes them.
// PROCESS: GUESS (48 Edit and Write calls of 2026-12-29 took 0.2 s at the middle, one more than 30 s; S3017)
const EDIT_S: f64 = 5.0;

// Whether `word` is of what a command does beside its run: looks, small moves of files, and the shell's own words.
#[rustfmt::skip]
fn small(word: &str) -> bool {
    matches!(
        word,
        "tr" | "tee" | "read" | "test" | "local" | "[" | "wait" | "cd" | "echo" | "printf" | "cat" | "sed" | "awk"
            | "grep" | "head" | "tail" | "cut" | "sort" | "uniq" | "wc" | "ls" | "ps" | "pgrep" | "fuser" | "mkdir"
            | "cp" | "mv" | "rm" | "chmod" | "touch" | "date" | "uptime" | "diff" | "git" | "export" | "set" | "sleep"
            | "true" | "for" | "done" | "if" | "fi" | "kill" | "pkill" | "xargs" | "time" | "exit"
    )
}

pub const CHECKS: [&str; 8] = [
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
    // The turns `n` of the model that a step of it took; none of one that came before the model's first.
    pub fn turns(self, n: usize) -> Option<usize> {
        (![Self::Brief, Self::Start, Self::Ready].contains(&self)).then_some(n)
    }

    // What a step of it was.
    pub fn title(self) -> &'static str {
        match self {
            Self::HandIn => said("kinds", "hand-in"),
            Self::Check => said("kinds", "check"),
            Self::Onto => said("kinds", "onto"),
            Self::File => said("kinds", "file"),
            Self::Plan => said("kinds", "plan"),
            Self::Write => said("kinds", "write"),
            Self::Report => said("kinds", "report"),
            Self::Review => said("kinds", "review"),
            // a wait is told by what it waited for (`heading`)
            Self::Own | Self::Wait => said("kinds", "own"),
            Self::Read => said("kinds", "read"),
            Self::Brief => said("kinds", "brief"),
            Self::Start => said("kinds", "start"),
            Self::Ready => said("kinds", "ready"),
        }
    }
}

// `command` without the texts it hands a program: the lines from a `<<` to its end word.
pub fn bare(command: &str) -> String {
    // one that hands no text and holds no comment is not looked through line by line for them (S3613)
    if !command.contains("<<") && !command.contains('#') {
        return command.lines().collect::<Vec<_>>().join("\n");
    }
    let mut out = Vec::new();
    let mut end: Option<String> = None;
    for line in command.lines() {
        if let Some(word) = &end {
            // asked by its first letters: a text handed on is most of a long command
            if line.trim_start().starts_with(word.as_str()) && line.trim() == word {
                end = None;
            }
            continue;
        }
        // a comment asks nothing: `# a harness no make target builds` was told as `make target` for 3 min 13 s (S3059)
        let line = line.split_once(" # ").map_or(line, |(said, _)| said);
        if line.trim_start().starts_with('#') {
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

// Whether the word after `before` is a command, not a word of a text: `"why": "which variables a make of the lane"` was told as `make of`.
fn commands(before: &str) -> bool {
    let before = before.trim_end_matches([' ', '\t']);
    let opens = |c: char| "\n;&|(){`!".contains(c);
    if before.is_empty() || before.ends_with(opens) {
        return true;
    }
    let line = before.rsplit(opens).next().unwrap_or_default();
    if let Some(asked) = before.strip_suffix(['"', '\'']) {
        let quote = &before[asked.len()..];
        // one that closes ends a setting before the command: `MSG="x y" make z`
        let closes = before.matches(quote).count() % 2 == 0;
        let sets = line
            .split_whitespace()
            .next()
            .is_some_and(|w| w.contains('='));
        return if closes {
            sets
        } else {
            asked.trim_end().ends_with("-c")
        };
    }
    let word = line.split_whitespace().next_back().unwrap_or_default();
    let first = line.split_whitespace().find(|w| !w.contains('='));
    // `A=1 timeout -k 5 170 make x`, `then make x`
    word.contains('=') && first.is_none()
        || [
            "then", "do", "else", "if", "while", "until", "exec", "nohup", "time", "env",
        ]
        .contains(&word)
        || line.split_whitespace().any(|w| w == "timeout")
            && word.trim_end_matches(['s', 'm']).parse::<f64>().is_ok()
}

// Every make target `command` asks.
pub fn targets(command: &str) -> Vec<String> {
    targets_of(&bare(command))
}

// The same of a command as [`bare`] has it.
fn targets_of(bare: &str) -> Vec<String> {
    let breaks = |c: char| c.is_whitespace() || ";&|()`\"'".contains(c);
    let mut out: Vec<String> = Vec::new();
    for (at, _) in bare.match_indices("make") {
        let (before, rest) = (&bare[..at], &bare[at + 4..]);
        if !rest.starts_with(char::is_whitespace) || !commands(before) {
            continue;
        }
        let mut words = rest.split(breaks).filter(|w| !w.is_empty());
        let target = words.find(|w| !w.starts_with('-') && !w.contains('='));
        let target = target.filter(|t| {
            t.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        });
        out.extend(target.map(str::to_owned).filter(|t| !out.contains(t)));
    }
    out
}

// Whether `command`, or a script written before that it ran, hands work in, and whether it only brings work onto `staging`: both are asked by
// `make builder-done`, and the GM read the second as a hand-in that compiled (S3234).
// PROCESS: TASK_USAGE_LOGGED.ttt_nothing_reads_wrong
pub fn hands(command: &str, scripts: &Scripts) -> (bool, bool) {
    let own = bare(command);
    let ran = runs(&own);
    let ran = ran.iter().filter_map(|p| scripts.get(&ran_first(p)));
    let mut texts: Vec<String> = ran.map(bare).collect();
    texts.push(own);
    let (mut hands, mut brings) = (false, false);
    for text in texts.iter().filter(|t| t.contains("builder-done")) {
        let all = text.contains("export ONTO_STAGING=");
        let asks = |p: &&str| targets(p).iter().any(|t| t == "builder-done");
        for part in parts(text).iter().filter(|p| asks(p)) {
            let onto = all || part.contains("ONTO_STAGING=");
            brings |= onto;
            hands |= !onto;
        }
    }
    (hands, brings)
}

// Whether `command` brings work onto `staging` and hands in nothing.
pub fn only_brings(command: &str) -> bool {
    command.contains("builder-done") && hands(command, &Scripts::new()) == (false, true)
}

// The make targets `command` asks, in words: `of` each, but for a hand-in that only brings the work onto `staging`.
pub fn each_made(command: &str, of: impl Fn(&str) -> String) -> Vec<String> {
    let brings = only_brings(command);
    let made = targets(command);
    let said = made.iter().map(|t| match t.as_str() {
        "builder-done" if brings => Kind::Onto.title().to_owned(),
        t => of(t),
    });
    said.collect()
}

// What `command` ran after the last `make` in it, by the names of the programs: `git status`, `tail`. What only passes a `make`'s output
// on, as `| tail -5` does, is none.
pub fn after_make(command: &str) -> Vec<String> {
    let own = bare(command).replace("2>&1", "").replace("&>", ">");
    // a pipe goes on with its command: `||` does not
    let one = own.replace("||", ";").replace('|', " \u{1} ");
    let parts = parts(&one);
    let last = parts.iter().rposition(|p| !targets(p).is_empty());
    let mut out: Vec<String> = Vec::new();
    for part in last.map_or(&parts[..0], |n| &parts[n + 1..]) {
        let mut words = part.split_whitespace().skip_while(|w| w.contains('='));
        let Some(first) = words.next() else {
            continue;
        };
        let plain = first
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_./".contains(c));
        // these take no time
        let none = ["echo", "printf", "cd", "exit", "true", "fi", "done"];
        if !plain || none.contains(&first) {
            continue;
        }
        let name = match (first, words.find(|w| !w.starts_with('-'))) {
            ("git", Some(verb)) => format!("git {verb}"),
            _ => first.rsplit('/').next().unwrap_or(first).to_owned(),
        };
        if !out.contains(&name) {
            out.push(name);
        }
    }
    out
}

// Whether `command` writes a file that is not a scratch one.
pub fn writes(command: &str) -> bool {
    writes_as(command, &bare(command))
}

// The same of a command that [`bare`] has read as `bare`.
fn writes_as(command: &str, bare: &str) -> bool {
    // a command that works in a scratch folder alone changes nothing of the project
    let mut folders = bare.split("cd ").skip(1).peekable();
    if folders.peek().is_some() && folders.all(|f| f.starts_with("/tmp") || f.starts_with("/ext/"))
    {
        return false;
    }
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
        tool if AGENTS.contains(&tool) => return Kind::Review,
        "Bash" => {}
        _ => return Kind::Read,
    }
    let bare = bare(said);
    let targets = targets_of(&bare);
    let asks = |names: &[&str]| targets.iter().any(|t| names.contains(&t.as_str()));
    // whether one of its parts runs one of `programs`: asked once for them all, since it walks the whole command
    let runs = |programs: &[&str]| {
        let parts = bare.split(['\n', ';', '&', '|']);
        let mut first = parts.filter_map(|p| p.split_whitespace().find(|w| !w.contains('=')));
        first.any(|w| programs.contains(&w))
    };
    let wrote = writes_as(said, &bare) || said.contains("<<") && said.contains("karo-reports");
    let brings = asks(&["builder-done"]) && only_brings(said);
    if asks(&["builder-done"]) && !brings {
        Kind::HandIn
    } else if asks(&CHECKS) {
        Kind::Check
    } else if brings {
        Kind::Onto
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
    } else if runs(&["sleep", "until", "while"])
        || program::tail_waits(&bare)
        // `P=$(pgrep -f x); [ -n "$P" ] && timeout 110 tail --pid=$P -f /dev/null`, whatever it reads after
        || bare.contains("tail --pid=")
        // `timeout 165 bash -c 'until grep -q x log; do sleep 3; done'`
        || bare.contains("until ") && bare.contains("; do sleep ")
    {
        Kind::Wait
    } else if runs(&["python3", "bash", "cargo", "timeout"])
        || targets.iter().any(|t| t != "plan-section")
        || wrote
        // a program run by its path is no reading either, where it took its time
        || ran_on(call) && !self::runs(&bare).is_empty()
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
pub fn parts(bare: &str) -> Vec<&str> {
    let (mut out, mut quote, mut from) = (Vec::new(), None, 0);
    // each of these is one byte, and no byte of a longer letter: each part is a piece of the command's own text (S3653)
    for (at, b) in bare.bytes().enumerate() {
        match quote {
            Some(q) if b == q => quote = None,
            None if b == b'"' || b == b'\'' => quote = Some(b),
            None if matches!(b, b'\n' | b';' | b'&' | b'|') => {
                out.push(&bare[from..at]);
                from = at + 1;
            }
            _ => {}
        }
    }
    out.push(&bare[from..]);
    out
}

// The parts of the command `bare` that are more than a look or a small move of files.
pub fn runs(bare: &str) -> Vec<String> {
    let whole = if bare.contains("2>&1") || bare.contains("&>") {
        bare.replace("2>&1", "").replace("&>", ">").into()
    } else {
        Cow::Borrowed(bare)
    };
    let parts = parts(&whole).into_iter().map(|p| {
        // `r(){ A=1 ./x` runs `./x`
        let p = p
            .split_once("(){")
            .or(p.split_once("() {"))
            .map_or(p, |(_, body)| body);
        let p = p.trim().trim_start_matches(['(', '{', ' ']);
        let p = p.trim_start_matches("do ").trim_start_matches("then ");
        // what is timed is what ran: `time ./x` was told as reading (S3113)
        let p = p.strip_prefix("time ").unwrap_or(p);
        // `B=$(ls -t x` runs `ls`
        let of_name = p.split_once("=$(").filter(|(n, _)| !n.contains(' '));
        of_name.map_or(p, |(_, asked)| asked)
    });
    let runs = parts.filter(|p| {
        let first = p.split_whitespace().find(|w| !w.contains('='));
        first.is_some_and(|w| {
            !small(w.trim_end_matches(')')) && !w.starts_with(['#', ')', '}', '-'])
        })
    });
    runs.map(str::to_owned).collect()
}

// The part of the command `bare` that its seconds went on: the first of its [`runs`], one that reads its program from the command itself
// (an edit, mostly) only where there is no other; else its last line.
fn main_part(bare: &str) -> String {
    let runs = runs(bare);
    let main = runs.iter().find(|p| !p.contains("<<")).or(runs.first());
    let last = || bare.lines().rfind(|l| !l.trim().is_empty());
    let main = main.map(String::as_str).or_else(last);
    main.unwrap_or_default().to_owned()
}

// What `command` ran beside its `make`, or nothing: its seconds before the first logged step and after the last went on that.
pub fn beside_make(command: &str) -> Option<String> {
    let runs = runs(&bare(command));
    let own = |p: &&String| !p.contains("<<") && !p.split_whitespace().any(|w| w == "make");
    runs.iter().find(own).cloned()
}

// Whether `command` waits for something, beside its `make`, that the `make` is not: its seconds are that wait's.
pub fn waits_beside(command: &str) -> bool {
    let bare = bare(command);
    let sleeps = |p: &str| {
        let first = p.split_whitespace().find(|w| !w.contains('='));
        first.is_some_and(|w| ["sleep", "wait"].contains(&w))
    };
    bare.contains("tail --pid=") || parts(&bare).into_iter().any(sleeps)
}

// What words of a command say that it was for, by its key in the purposes, the first that any holds: no command says so itself, and a script's text
// is not asked (S3222).
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way
const FOR: [(&[&str], &str); 8] = [
    (&["cargo "], "trial"),
    // a built test program run by its path is known by its own options
    (&["tests/", "test.sh", "--exact", "--test-threads"], "tests"),
    (&["trial", "-try.", "/try"], "trying"),
    (&["karo-gate", "l7r-gate", "/release/", "/debug/"], "tool"),
    (
        &[
            ".claude/projects",
            "karo-events",
            ".jsonl",
            "builder-pool.log",
            "\"tool_use\"",
        ],
        "logs",
    ),
    (&[".write(", "write_text"], "by-script"),
    (&["json.load", "open(", "read_text"], "reading"),
    (&["git "], "history"),
];

// What a program is for, by its own name, where no word of the command says more.
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way
const PROGRAMS: [(&[&str], &str); 6] = [
    (&["sed", "perl", "patch"], "by-command"),
    (&["find", "rg"], "searching"),
    (&["cmp", "diff", "comm"], "comparing"),
    (&["tar", "cp", "rsync", "unzip"], "copies"),
    (&["ps", "pgrep", "top"], "machine"),
    (&["python3", "awk", "jq"], "figures"),
];
// Those that only wait.
const IDLE: [&str; 2] = ["tail", "sleep"];

// A wait for a command that went on without its call.
pub fn earlier() -> &'static str {
    said("waits", "earlier")
}

// A program that nothing says the purpose of.
pub fn unsaid() -> &'static str {
    said("purposes", "unsaid")
}

// The words that stand before the program a command runs, and are not it.
const BEFORE: [&str; 7] = ["timeout", "nohup", "time", "exec", "bash", "sh", "cd"];

// The text of every script that `calls` wrote, by its file's name.
#[derive(Debug, Default)]
pub struct Scripts<'a> {
    wrote: HashMap<&'a str, &'a str>,
    // The text of each script of the project's own that a command ran ([`super::script::saved`]).
    pub saved: HashMap<String, String>,
}

impl Scripts<'_> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.wrote.get(name).copied()
    }
}

// Those that the calls `calls` wrote, with `cat > <file> <<'E'` or by the `Write` tool, the last text of a name standing.
pub fn scripts(calls: &[Call]) -> Scripts<'_> {
    let mut out = Scripts::new();
    for call in calls {
        let command = call.command.as_str();
        if !call.wrote.is_empty() {
            let name = command.rsplit('/').next().unwrap_or_default();
            out.wrote.insert(name, &call.wrote);
            continue;
        }
        for at in command.split("cat > ").skip(1) {
            let Some((file, text)) = at.split_once("<<") else {
                continue;
            };
            let name = file.trim().rsplit('/').next().unwrap_or_default();
            let mut lines = text.lines();
            let end = lines.next().unwrap_or_default().split([' ', ';', '&']);
            let end = end.map(|w| w.trim_matches(['\'', '"'])).next();
            // the body begins on the line after the end word
            let text = text.split_once('\n').map_or("", |t| t.1);
            let body = end.and_then(|e| text.split_once(&format!("\n{e}\n")));
            // one that ends the command has no line after its end word
            let last = || end.and_then(|e| text.strip_suffix(&format!("\n{e}")));
            let body = body.map(|b| b.0).or_else(last);
            out.wrote.insert(name, body.unwrap_or(text));
        }
    }
    out
}

// The file name of what the command `part` ran: a script's, and not that of the program which reads it. One that it only names, as
// `tail --pid=$(pgrep -f x.sh)` does, it did not run.
pub fn ran_first(part: &str) -> String {
    let reads = ["env", "python3", "perl"];
    let mut words = part.split_whitespace().map(|w| w.trim_matches(QUOTES));
    let first = words.find(|w| {
        let option = w.starts_with(|c: char| c == '-' || c.is_ascii_digit()) || w.contains('=');
        !option && !BEFORE.contains(w) && !reads.contains(w)
    });
    let name = first.and_then(|w| w.rsplit('/').next());
    name.unwrap_or_default().to_owned()
}

// The make that a launcher of our tools asks for the build that it needs.
const BUILDS: &str = "rust-tool-cache";

// WHAT MAKES A COMMAND STARTED (S3113): those its own line asks for, and those that a script it ran names, or a script that one ran. The
// steps of such a make are the command's parts in order, and none ran beside it.
// PROCESS: TASK_USAGE_LOGGED.ttt_together_stands_together
#[derive(Debug, Default)]
pub struct Asked {
    targets: Vec<String>,
    // The words of each text that its shell ran.
    texts: Vec<BTreeSet<String>>,
    // Whether it ran a script that no call wrote, so that nothing tells what it asked for.
    pub unread: bool,
}

impl Asked {
    pub fn of(command: &str, scripts: &Scripts) -> Self {
        let mut out = Self {
            targets: targets(command),
            ..Self::default()
        };
        let (mut left, mut seen) = (vec![command], BTreeSet::new());
        while let Some(text) = left.pop() {
            for part in runs(&bare(text)) {
                // a program that reads its text from the command itself
                if part.contains("<<") {
                    out.read(text);
                    continue;
                }
                let name = ran_first(&part);
                let held = scripts.get(name.as_str());
                let script = [".sh", ".py", ".pl"].iter().any(|e| name.ends_with(e));
                out.unread |= script && held.is_none();
                if let Some(held) = held.filter(|_| seen.insert(name)) {
                    out.read(held);
                    left.push(held);
                }
            }
        }
        out
    }

    fn read(&mut self, text: &str) {
        // most scripts say it nowhere, and their words are not wanted
        if !text.contains("make") {
            return;
        }
        let apart = |c: char| !(c.is_ascii_alphanumeric() || c == '-');
        let words: BTreeSet<String> = text.split(apart).map(str::to_owned).collect();
        if words.contains("make") {
            self.texts.push(words);
        }
    }

    // Whether it asked for the make `target`, a step of which it was, or for a tool of ours, whose launcher builds it under no make's name or its
    // own ([`BUILDS`]); `began`, whether that run began while this command ran, where nothing else tells.
    pub fn started(&self, target: &str, began: bool) -> bool {
        let named = if target.is_empty() || target == BUILDS {
            self.any()
        } else {
            self.targets.iter().any(|t| t == target)
                || self.texts.iter().any(|t| t.contains(target))
        };
        named || self.unread && began
    }

    // Whether it is known to have asked for a make.
    pub fn any(&self) -> bool {
        !self.targets.is_empty() || !self.texts.is_empty()
    }
}

// What `call`, a command of its own that ran no script's file, was for: by what it ran, then by the program that stands in it.
// A program that no list here knows is told as one that nothing says the purpose of: its name tells a reader nothing. Asked where [`super::why`] found no better words.
pub fn purpose(call: &Call) -> String {
    let of = |text: &str| {
        let held = FOR.iter().find(|f| f.0.iter().any(|w| text.contains(w)));
        held.map(|f| f.1)
    };
    let runs = runs(&bare(&call.command));
    let mut ran = runs.iter().filter(|p| !p.contains("<<"));
    let said = ran.find_map(|p| of(p));
    // a program written out in the command: what its code does, and no word of its texts
    let handed = script::code(&call.command);
    if let Some(key) = said.or_else(|| of(&handed)) {
        return self::said("purposes", key).to_owned();
    }
    let program = program(&runs);
    if program.is_some_and(|name| IDLE.contains(&name)) {
        return self::said("waits", "run").to_owned();
    }
    let known = program.and_then(|name| PROGRAMS.iter().find(|p| p.0.contains(&name)));
    known
        .map_or(unsaid(), |p| self::said("purposes", p.1))
        .to_owned()
}

// Whether the command `run`, which stood beside a `make`, changes the files that the `make` then reads: builders write perl for that alone. The words that
// it puts in, `cargo test` say, tell nothing of what it is for.
pub fn changes_files(run: &str) -> bool {
    let name = program(&[run.to_owned()]).map(str::to_owned);
    // a script's file has one name each time that it runs
    script_of(&[run.to_owned()]).is_none()
        && name.is_some_and(|n| n == "perl" || n == "sed" && run.contains(" -i"))
}

const QUOTES: [char; 3] = ['\'', '"', '('];

// The name of the program that the command whose parts are `runs` ran; none where none can be read.
fn program(runs: &[String]) -> Option<&str> {
    // the `make` beside it is told by its own steps
    let own = |p: &&String| !p.contains("<<") && !p.split_whitespace().any(|w| w == "make");
    // a look for a program takes no time worth telling: what ran after it does
    let idle = ["which", "true"];
    let works = |p: &&String| {
        own(p)
            && !p
                .split_whitespace()
                .next()
                .is_some_and(|w| idle.contains(&w))
    };
    let run = runs
        .iter()
        .find(works)
        .or_else(|| runs.iter().find(own))
        .or(runs.first())?;
    let mut words = run.split_whitespace();
    let program = words.find(|w| {
        let w = w.trim_matches(QUOTES);
        let named = w.starts_with(|c: char| c.is_ascii_alphabetic() || "$./~".contains(c));
        named && !BEFORE.contains(&w) && !w.contains(['=', ')', '+'])
    })?;
    program.trim_matches(QUOTES).rsplit('/').next()
}

// What `call`, whose seconds no step tells, is called on the page: as [`told`] has it, but a command by what it was for, `why`, and then the
// script or program that ran: its own line tells a reader of neither (the GM, 2026-12-30, S3108).
// PROCESS: TASK_USAGE_LOGGED.ttt_line_clear_alone
pub fn on_page(call: &Call, why: &str) -> String {
    let runs = runs(&bare(&call.command));
    if !by_program(call) {
        let row = told(call);
        // a command that saved edits and then ran something is named by each (S3222)
        let ran = |p: &String| !p.contains("<<") && !changes_files(p);
        let both = saves(call) && why != unsaid() && call.tool == "Bash" && runs.iter().any(ran);
        return if both {
            put("commands", "saving-and", &[("what", &why)])
        } else {
            row
        };
    }
    match script_of(&runs).or_else(|| program(&runs).map(str::to_owned)) {
        Some(name) if name == "which" => said("commands", "which").to_owned(),
        Some(name) if why.contains(&format!("`{}`", short(&name, super::short::NAME))) => {
            why.to_owned()
        }
        // a name that only the shell knows tells a reader nothing
        Some(name) if !name.starts_with('$') && name != "true" => {
            put("commands", "program", &[("what", &why), ("program", &name)])
        }
        _ => why.to_owned(),
    }
}

// Whether [`on_page`] says `call` by its purpose and its program: its own line is then the whole that the page keeps behind it. So it is of a
// command that [`told`] has no other word for than its own line, a `make` that the words do not know among them.
pub fn by_program(call: &Call) -> bool {
    let made = targets(&call.command);
    match (AGENTS.contains(&call.tool.as_str()), made.first()) {
        (true, _) => false,
        (_, Some(_)) if made.iter().any(|t| t == "wait-reply") => false,
        (_, Some(first)) => {
            let brings = first == "builder-done" && only_brings(&call.command);
            !brings && super::short::known(first).is_none()
        }
        _ => kind(call) == Kind::Own,
    }
}

// Whether the seconds of `call` that no step tells are told as the edits saved.
fn saves(call: &Call) -> bool {
    let other = AGENTS.contains(&call.tool.as_str()) || !targets(&call.command).is_empty();
    !other && [Kind::Write, Kind::Plan, Kind::Report].contains(&kind(call))
}

// The file name of the script that the command whose parts are `runs` ran.
fn script_of(runs: &[String]) -> Option<String> {
    let of = |p: &String| {
        let mut words = p.split_whitespace().map(|w| w.trim_matches(QUOTES));
        let one = words.find(|w| [".py", ".sh", ".pl"].iter().any(|e| w.ends_with(e)))?;
        one.rsplit('/').next().map(str::to_owned)
    };
    runs.iter().filter(|p| !p.contains("<<")).find_map(of)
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

// The tools that send an agent its work.
const AGENTS: [&str; 3] = ["Agent", "Task", "SendMessage"];

// The seconds of `call` that no step tells, by what it ran.
pub fn told(call: &Call) -> String {
    let made = targets(&call.command);
    let known = match kind(call) {
        _ if AGENTS.contains(&call.tool.as_str()) => said("commands", "reviewer"),
        _ if made.iter().any(|t| t == "wait-reply") => said("waits", "review"),
        _ if !made.is_empty() => {
            let each = each_made(&call.command, super::names::made);
            return each.join(said("joins", "and"));
        }
        Kind::Read => said("commands", "read"),
        Kind::Write | Kind::Plan | Kind::Report => said("commands", "saving"),
        Kind::Wait => earlier(),
        _ => {
            let main = main_part(&bare(&call.command));
            if !main.contains("<<") {
                return put("commands", "line", &[("line", &short(&main, 60))]);
            }
            said("commands", "written-out")
        }
    };
    known.to_owned()
}

#[cfg(test)]
mod tests {
    use super::{after_make, Kind};

    // Catches a wait given a title of its own, and an empty part of a command named as a program.
    // Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
    #[test]
    fn a_wait_is_titled_as_own_work_and_an_empty_part_names_no_program() {
        assert_eq!(Kind::Wait.title(), Kind::Own.title());
        assert_eq!(
            after_make("make t ;; git status"),
            after_make("make t ; git status")
        );
    }
}
