// `ttt-page-hooks`: A PAGE OF `make ttt`, or of `make promotion-report`, IS READ BY THE GM IN A BROWSER, NEVER BY A MODEL, whose tokens its tags would cost: a Read, a Grep or a
// Bash command that shows one, or a script the command hands to an interpreter that opens one, is refused with the command that prints
// the same report as text. A command that only lists, counts or removes the pages passes, and so do a mention of the folder and the text
// files that stand in it. A script that only holds a page's path, as a test's text does, opens none and passes.
// `TTT_PAGE_OK="<why>"` escapes a Bash command, for a look at the page's own form.
//
// THE HABIT IS REFUSED, NOT EVASION: a path that a script builds as it runs, a copy read elsewhere, and a script file that another call wrote
// are not seen.
// PROCESS: TASK_USAGE_LOGGED.ttt_page_for_the_gm

use std::collections::BTreeMap;

use karo_base::escape::{escape_or_refuse, Escape};
use karo_base::state::field;
use karo_hooks::protocol::{Answer, Event, Guard};
use karo_os::log;
use karo_os::session::Session;
use karo_text::shape::shlex;
use karo_text::spelled::{command_at, name_of};
use karo_tree_walk::tree::{commands, shown};

// The guard.
pub const GUARD: Guard = Guard {
    name: "ttt-page-hooks",
    events: &["PreToolUse"],
    matcher: "Bash|Read|Grep",
    decide,
};

// The folder of the pages, in the repository's common directory (`rust/gate/crates/measure_usage`'s `ttt/page.rs`).
const DIR: &str = "karo-ttt-pages";

// How the name of a page of `make promotion-report` opens.
const PROMOTIONS: &str = "promotions-";

// What names a page and shows none of its text.
const PASS: [&str; 24] = [
    "ls",
    "stat",
    "wc",
    "du",
    "find",
    "rm",
    "mv",
    "cp",
    "touch",
    "test",
    "[",
    "echo",
    "printf",
    "mkdir",
    "chmod",
    "git",
    "make",
    "basename",
    "dirname",
    "realpath",
    "readlink",
    "sha256sum",
    "md5sum",
    "pushd",
];
// What searches a folder's files where it is given the folder, its first word being what it looks for.
const SEARCH: [&str; 5] = ["grep", "egrep", "fgrep", "rg", "ag"];
const RUNS: [&str; 6] = ["python", "node", "perl", "ruby", "bash", "sh"];
// What opens or lists a file by its path in a script of a language other than the shell's.
const CALLS: [&str; 11] = [
    "open(",
    "open ",
    "Path(",
    "Dir[",
    "read(",
    "readlines(",
    "readFile(",
    "readFileSync(",
    "readdirSync(",
    "glob(",
    "listdir(",
];
// The shell's words that a command may stand after.
const KEYWORDS: [&str; 7] = ["do", "then", "else", "if", "while", "!", "{"];

// The page that `text` holds the path of, by its name with no ending: empty for several or for the folder; none where it names no page.
fn page(text: &str, folder: bool) -> Option<String> {
    text.match_indices(DIR).find_map(|(at, _)| {
        let rest = &text[at + DIR.len()..];
        let end = rest.find(|c: char| c.is_whitespace() || "'\"`;)|&<>".contains(c));
        let rest = rest[..end.unwrap_or(rest.len())].trim_start_matches('/');
        let name = rest.strip_suffix(".html").unwrap_or_default();
        let several = name.is_empty() || name.contains(['*', '?', '$', '{', '[']);
        let named = rest.ends_with(".html") || rest.ends_with('*') || rest.is_empty() && folder;
        // a name with no folder before it stands in code or prose
        (named && text[..at].ends_with('/')).then(|| {
            if several {
                String::new()
            } else {
                name.to_owned()
            }
        })
    })
}

// What `rest`, the text after a call's opening, hands that call: up to the parenthesis that closes it.
fn arguments(rest: &str) -> &str {
    let mut deep = 0usize;
    let close = rest.find(|c: char| {
        let closes = c == ')' && deep == 0;
        deep += usize::from(c == '(');
        deep = deep.saturating_sub(usize::from(c == ')'));
        closes
    });
    &rest[..close.unwrap_or(rest.len())]
}

// The page that the script `code` opens: one whose path a call that reads is handed, as written or by a name given it.
// A path that only stands in the text, as in a test that the script writes, opens nothing.
// PROCESS: TASK_USAGE_LOGGED.ttt_page_for_the_gm
fn opened(code: &str) -> Option<String> {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let mut named: Vec<(&str, String)> = Vec::new();
    for stmt in code.split(['\n', ';']) {
        let of = |text: &str, named: &[(&str, String)]| {
            let held = |name: &str| text.split(|c| !word(c)).any(|w| w == name);
            let by_name = || named.iter().find(|n| held(n.0)).map(|n| n.1.clone());
            page(text, true).or_else(by_name)
        };
        let calls = CALLS.iter().flat_map(|call| {
            let found = stmt.match_indices(call);
            found.map(|(at, _)| &stmt[at + call.len()..])
        });
        for rest in calls {
            if let Some(name) = of(arguments(rest), &named) {
                return Some(name);
            }
        }
        let looped = stmt.trim_start().strip_prefix("for ");
        let given = looped.and_then(|l| l.split_once(" in "));
        let Some((left, value)) = given.or_else(|| stmt.split_once('=')) else {
            continue;
        };
        let left = left.split(':').next().unwrap_or_default();
        let name = left.split(|c| !word(c)).rfind(|w| !w.is_empty());
        if let (Some(name), Some(page)) = (name, of(value, &named)) {
            named.push((name, page));
        }
    }
    None
}

// Whether the program `name` is a shell.
fn is_shell(name: &str) -> bool {
    ["bash", "sh"].contains(&name)
}

// Whether the body that `line` opens is the shell's: handed to one, or written to a script of it.
fn is_shell_body(line: &str) -> bool {
    let words = line.split([' ', '|', ';', '&', '<', '>']);
    words
        .map(name_of)
        .any(|w| is_shell(w) || w.ends_with(".sh"))
}

// `cmd` with no heredoc's body, and each body with the line that opens it.
fn bodies(cmd: &str) -> (String, Vec<(&str, String)>) {
    let (mut bare, mut out) = (String::new(), Vec::new());
    let mut lines = cmd.lines();
    while let Some(line) = lines.next() {
        bare.push_str(line);
        bare.push('\n');
        let opened = line.split_once("<<").filter(|(_, d)| !d.starts_with('<'));
        let Some((_, word)) = opened else {
            continue;
        };
        let word = word.trim_start_matches(['-', ' ', '\'', '"', '\\']);
        let end = word.find(|c: char| !(c.is_alphanumeric() || "_-.".contains(c)));
        let end = &word[..end.unwrap_or(word.len())];
        if end.is_empty() {
            continue;
        }
        let body: Vec<&str> = lines
            .by_ref()
            .take_while(|l| l.trim_start_matches('\t') != end)
            .collect();
        out.push((line, body.join("\n")));
    }
    (bare, out)
}

// Whether the body that `line` opens is run: handed to an interpreter, or written to a file that the rest of the command, `bare`, names.
fn is_run(line: &str, bare: &str) -> bool {
    let before = line.split("<<").next().unwrap_or_default();
    let last = before.rsplit(['|', ';', '&']).next().unwrap_or_default();
    let file = line
        .split_once('>')
        .map_or("", |(_, f)| f.trim_start_matches(['>', ' ']));
    let file = file.split([' ', ';', '&', '<']).next().unwrap_or_default();
    let name = name_of(file);
    let named = |l: &str| l != line && l.contains(name);
    let words = last.split_whitespace();
    let handed = words
        .map(name_of)
        .any(|w| RUNS.iter().any(|r| w.starts_with(r)));
    handed && file.is_empty() || !name.is_empty() && bare.lines().any(named)
}

// `word` with each of `vars` in it put in.
fn valued(word: &str, vars: &BTreeMap<String, String>) -> String {
    let mut out = word.to_owned();
    // the longest name first, so that `$PAGES` is not read as `$P`
    for (name, value) in vars.iter().rev() {
        out = out
            .replace(&format!("${{{name}}}"), value)
            .replace(&format!("${name}"), value);
    }
    out
}

// The page that the command `cmd`, run in `cwd`, shows: its name, empty for several.
pub(crate) fn shows(cmd: &str, cwd: &str) -> Option<String> {
    if !cmd.contains(DIR) && !cwd.contains(DIR) {
        return None;
    }
    let (bare, bodies) = bodies(cmd);
    let opens = |(line, body): &(&str, String)| {
        let run = body.contains(".html") && is_run(line, &bare);
        let read = || {
            if is_shell_body(line) {
                shows(body, cwd)
            } else {
                opened(body)
            }
        };
        run.then(read).flatten()
    };
    if let Some(name) = bodies.iter().find_map(opens) {
        return Some(name);
    }
    let mut dir = cwd.to_owned();
    let mut vars = BTreeMap::new();
    for piece in commands(&bare) {
        let Some(words) = shlex(&shown(&piece)) else {
            continue;
        };
        let own = words
            .iter()
            .take_while(|w| KEYWORDS.contains(&w.as_str()))
            .count();
        let words: Vec<String> = words[own..].iter().map(|w| valued(w, &vars)).collect();
        for (name, value) in words.iter().filter_map(|w| w.split_once('=')) {
            vars.insert(name.to_owned(), value.to_owned());
        }
        if let [first, name, _, value, ..] = words.as_slice() {
            if first == "for" {
                vars.insert(name.clone(), value.clone());
                continue;
            }
        }
        let Some((program, args)) = words[command_at(&words)..].split_first() else {
            continue;
        };
        let program = name_of(program);
        let mut operands: Vec<&String> = args.iter().filter(|a| !a.starts_with('-')).collect();
        if program == "cd" {
            dir = operands.first().map_or(dir, |to| (*to).clone());
            continue;
        }
        if PASS.contains(&program) {
            continue;
        }
        let searches = SEARCH.contains(&program);
        if searches && !operands.is_empty() {
            operands.remove(0);
        }
        let standing = dir.trim_end_matches('/').ends_with(DIR);
        // the walk takes the program of a `python3 -c '...'` out of the words, so it is read where it stands
        let written = args.iter().any(|a| ["-c", "-e"].contains(&a.as_str()));
        if written && RUNS.iter().any(|r| program.starts_with(r)) {
            // another language's program is read as a script, not as a path the command is given
            if !is_shell(program) {
                let given = args
                    .windows(2)
                    .filter(|w| ["-c", "-e"].contains(&w[0].as_str()));
                let given: Vec<&String> = given.map(|w| &w[1]).collect();
                operands.retain(|o| !given.contains(o));
            }
            let found = if is_shell(program) {
                page(&bare, false)
            } else {
                opened(&bare)
            };
            if let Some(name) = found {
                return Some(name);
            }
        }
        let of = |word: &&String| {
            let here = standing && !word.contains('/');
            let word = if here {
                format!("/{DIR}/{word}")
            } else {
                (*word).clone()
            };
            page(&word, searches)
        };
        if let Some(name) = operands.iter().find_map(of) {
            return Some(name);
        }
    }
    None
}

// The refusal of the page `name`, empty for several.
fn refusal(name: &str) -> String {
    // several pages may be of both reports
    let (name, other) = if name.is_empty() {
        let other = "make promotion-report TEXT=<the page's name>   of a page whose name opens with `promotions-`\n";
        ("<the page's name>", other)
    } else {
        (name, "")
    };
    // the report on promotions keeps its pages in the same folder
    if name.starts_with(PROMOTIONS) {
        return format!(
            "BLOCKED (ttt-page): a page of `make promotion-report` is for the GM's browser. Read the same report as text:\n\
    make promotion-report TEXT={name}\n\
To look at the page's own form: TTT_PAGE_OK=\"<why>\" in a Bash command."
        );
    }
    format!(
        "BLOCKED (ttt-page): a page of `make ttt` is for the GM's browser. Read the same report as text:\n\
    make ttt TEXT={name}   each task's totals and its numbered steps\n\
    make ttt TEXT={name} STEP=<task>.<n>   what one step was made of; STEP=<task>, all of a task\n\
    FULL=1 with either: nothing left out, the commands' text too\n\
    {other}\
To look at the page's own form: TTT_PAGE_OK=\"<why>\" in a Bash command."
    )
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let Some(input) = event.input.get("tool_input") else {
        return Vec::new();
    };
    let cmd = field(input, "command");
    let name = match event.tool() {
        "Bash" => shows(cmd, field(&event.input, "cwd")),
        "Read" => page(field(input, "file_path"), false),
        // a search of the folder that asks for other files than the pages is none of them
        _ => page(field(input, "path"), !field(input, "glob").contains(".txt")),
    };
    let Some(name) = name else {
        return Vec::new();
    };
    let fire = |what: &str, why: &str, rule: &str| {
        log::fire("ttt-page", what, why, rule, &event.input, session);
    };
    match escape_or_refuse(cmd, "TTT_PAGE_OK") {
        Escape::Escaped(why) => {
            fire("escaped", &why, "ttt-page-ok");
            return Vec::new();
        }
        Escape::Refused(text) => {
            fire("blocked", &name, "TTT_PAGE_OK-no-reason");
            return vec![Answer::Refuse(text)];
        }
        Escape::None => {}
    }
    fire("blocked", &name, "page-read");
    vec![Answer::Refuse(refusal(&name))]
}

#[cfg(test)]
mod tests;
