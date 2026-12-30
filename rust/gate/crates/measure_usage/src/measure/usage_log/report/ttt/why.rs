// WHAT A COMMAND OF A BUILDER'S OWN WAS FOR (S3061), in the words nearest to why it ran. The GM, 2026-12-30: "something that is six whole
// minutes just described as running a script of its own is not helpful, and is in fact deeply confusing". Read in this order:
//
// 1. its `description`, which `docs/instructions/builder/common.md` asks of a command that will take over 30 s;
// 2. what the builder said in the same message, its "I'm ..." or "I'll ..." ([`clause`]): 1 command in 10 has one;
// 3. the opening comment of the command, or of the script it runs ([`comment`]);
// 4. what it runs: a build, a profiler, a clock, a comparison, a make target ([`ran`]), and last a program by its name.
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way

use super::super::super::read::Call;
use super::calls::{bare, purpose, runs, short, targets, Scripts, CHECKS};
use super::names::Helps;
use super::short::asked;

// The letters of one purpose.
// PROCESS: GUESS (one line of the report, its time before it)
const LONG: usize = 80;

// `text` on one line, at most [`LONG`] letters, cut between words.
pub fn cut(text: &str, long: usize) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let line = line.replace('`', "'");
    if line.chars().count() <= long {
        return line;
    }
    let mut out = String::new();
    for word in line.split(' ') {
        if out.chars().count() + word.chars().count() >= long {
            break;
        }
        out.push_str(word);
        out.push(' ');
    }
    out.trim_end().to_owned() + "..."
}

// `text` with a small first letter, but for a name written in capitals.
fn lowered(text: &str) -> String {
    let mut letters = text.chars();
    let first = letters.next();
    let rest = letters.as_str();
    match first {
        Some(c) if !rest.starts_with(char::is_uppercase) => {
            c.to_lowercase().chain(rest.chars()).collect()
        }
        _ => text.to_owned(),
    }
}

fn vowel(c: char) -> bool {
    "aeiou".contains(c)
}

// The `-ing` form of the plain verb `verb`: split, splitting; time, timing; read, reading.
fn ing(verb: &str) -> String {
    let letters: Vec<char> = verb.chars().collect();
    let groups = letters.iter().enumerate();
    let groups = groups.filter(|(n, c)| vowel(**c) && (*n == 0 || !vowel(letters[n - 1])));
    let one = groups.count() == 1;
    match letters[..] {
        [.., a, b, c] if one && !vowel(a) && vowel(b) && !vowel(c) && !"wxy".contains(c) => {
            format!("{verb}{c}ing")
        }
        [.., b, 'e'] if b != 'e' => format!("{}ing", &verb[..verb.len() - 1]),
        _ => format!("{verb}ing"),
    }
}

// The words that are no work, though they end as one does or stand after "I'll"; and those that point at what the reader has not seen.
const NO_WORK: [&str; 13] = [
    "nothing",
    "everything",
    "something",
    "anything",
    "during",
    "waiting",
    "going",
    "doing",
    "do",
    "need",
    "be",
    "wait",
    "string",
];
const POINTS: [&str; 12] = [
    "that's", "it's", "mine", "that", "those", "them", "it", "this", "both", "these", "all", "one",
];
// The words before which one of them points back too: "on that copy", "whether that's a quick fix".
const BEFORE: [&str; 11] = [
    "of", "on", "with", "for", "whether", "if", "to", "from", "in", "is", "at",
];
const ADVERBS: [&str; 7] = ["now", "first", "then", "next", "also", "just", "still"];

// What a builder says it is doing in `said`, the text of its message: the last clause that names a piece of work, and none that a reader
// could not follow alone ("fixing both").
pub fn clause(said: &str) -> Option<String> {
    let said = said.replace('\u{2019}', "'").replace('\n', ". ");
    let sentences = said
        .split(". ")
        .flat_map(|s| s.split("; "))
        .flat_map(|s| s.split(": "));
    let mut found = None;
    for sentence in sentences {
        let after = |marks: &[&str]| {
            marks
                .iter()
                .filter_map(|m| sentence.split_once(m))
                .map(|s| s.1)
                .next()
        };
        let (will, rest) = match (after(&["I'm ", "I am "]), after(&["I'll ", "I will "])) {
            (Some(rest), _) => (false, rest),
            (_, Some(rest)) => (true, rest),
            _ => (false, sentence),
        };
        let ends = [", ", " so I", " while ", " and I", ".", " now"];
        let end = ends
            .iter()
            .filter_map(|e| rest.find(e))
            .filter(|n| *n > 0)
            .min();
        let words = rest[..end.unwrap_or(rest.len())].split_whitespace();
        let words: Vec<&str> = words.skip_while(|w| ADVERBS.contains(w)).collect();
        let Some((verb, on)) = words.split_first().filter(|(_, on)| !on.is_empty()) else {
            continue;
        };
        let verb = verb.to_lowercase();
        let points = |w: &&str| POINTS.contains(w);
        let points = on.iter().take(2).any(points)
            || on
                .windows(2)
                .any(|w| BEFORE.contains(&w[0]) && points(&w[1]));
        let plain = verb.chars().all(|c| c.is_ascii_lowercase());
        if !plain || NO_WORK.contains(&verb.as_str()) || points {
            continue;
        }
        if will || verb.ends_with("ing") {
            let verb = if will { ing(&verb) } else { verb };
            found = Some(cut(&format!("{verb} {}", on.join(" ")), LONG));
        }
    }
    found
}

// The builder's own words for `call`: its description, else what it said beside it.
pub fn own_words(call: &Call) -> Option<String> {
    let described = lowered(cut(call.description.trim_end_matches('.'), LONG).as_str());
    Some(described)
        .filter(|d| !d.is_empty())
        .or_else(|| clause(&call.said))
}

// What the comment `line` says a script is for; none where it is no comment, or too short to say it.
fn of_line(line: &str) -> Option<String> {
    let text = line
        .trim()
        .strip_prefix('#')
        .filter(|t| !t.starts_with(['!', '#', '[']))?
        .trim();
    // a guard's escape says why the guard may let the command by, not what it is for
    if text.contains("_OK=") || text.contains("_OK:") {
        return None;
    }
    // `S1839: the refusals by cause`
    let text = text
        .split_once(": ")
        .filter(|(id, _)| !id.contains(' '))
        .map_or(text, |(_, t)| t);
    let text = text
        .split(". ")
        .next()
        .unwrap_or(text)
        .trim_end_matches(['.', ':']);
    // a long one ends at its last whole clause
    let ends = text.match_indices(", ").map(|m| m.0);
    let end = ends.take_while(|n| *n <= LONG).last();
    let text = end
        .filter(|_| text.len() > LONG)
        .map_or(text, |n| &text[..n]);
    let words = text.split_whitespace().count();
    (words > 2).then(|| {
        let said = lowered(&cut(text, LONG));
        if said.split(' ').next().is_some_and(|w| w.ends_with("ing")) {
            said
        } else {
            format!("running a script for this: {said}")
        }
    })
}

// The opening comment of `call`'s command, else of a script that it hands a program or runs by its name.
fn comment(call: &Call, scripts: &Scripts) -> Option<String> {
    let command = call.command.as_str();
    let own = command.lines().take(3).find_map(of_line);
    let handed = || {
        let (_, text) = command.split_once("- <<")?;
        of_line(text.lines().nth(1)?)
    };
    let by_name = || {
        let runs = runs(&bare(command));
        let named = runs.iter().flat_map(|p| p.split_whitespace());
        let mut texts = named.filter_map(|w| scripts.get(file(w)));
        texts.find_map(|t| t.lines().skip(1).take(3).find_map(of_line))
    };
    own.or_else(handed).or_else(by_name)
}

// The name of the file at the path `word`.
pub fn file(word: &str) -> &str {
    let word = word.trim_matches(['\'', '"']);
    word.rsplit('/').next().unwrap_or(word)
}

const PROFILERS: [&str; 5] = [
    "perf record",
    "perf report",
    "valgrind",
    "callgrind",
    "gdb ",
];
const CLOCKS: [&str; 4] = ["bin/time", "hyperfine", "perf stat", "perf_counter"];

// What `call` ran, where its programs say it: the first two things of these, in the order that they are done.
fn ran(call: &Call, (scripts, helps): (&Scripts, &Helps)) -> Option<String> {
    let bare = bare(&call.command);
    let runs = runs(&bare);
    let mut text = runs.join("\n");
    for word in runs.iter().flat_map(|p| p.split_whitespace()) {
        text += scripts.get(file(word)).copied().unwrap_or_default();
    }
    if runs.iter().all(|r| r.contains("<<")) {
        text += &call.command;
    }
    let has = |words: &[&str]| words.iter().any(|w| text.contains(w));
    let apart = |c: char| !(c.is_ascii_alphanumeric() || "-_./".contains(c));
    let word = |name: &str| {
        let mut words = [&bare, &text].into_iter().flat_map(|t| t.split(apart));
        words.any(|w| w == name)
    };
    let timed = has(&CLOCKS) || word("time");
    let both = [&text, &call.command]
        .iter()
        .any(|t| t.contains("old") && t.contains("new"));
    let mut out: Vec<String> = Vec::new();
    if has(&["cargo build", "cargo run", "rustc "]) {
        out.push("compiling a trial copy of the code".to_owned());
    }
    if has(&["cargo test"]) {
        out.push("running tests by hand".to_owned());
    }
    if has(&PROFILERS) {
        out.push("profiling to find what is slow".to_owned());
    }
    let changed = call.command.contains("OWN_BUILD=1");
    // a check's own seconds are the check's: asked here is what stood beside it
    let mut made = targets(&call.command);
    made.retain(|t| !CHECKS.contains(&t.as_str()) && t != "builder-done");
    if let Some(target) = made.first().filter(|_| timed || changed) {
        let its = if changed { "its changed " } else { "" };
        let verb = if timed { "timing" } else { "trying" };
        let on = if timed { "" } else { " on the real project" };
        out.push(format!("{verb} {its}'make {target}'{on}"));
    } else if !made.is_empty() {
        let mut each: Vec<String> = made.iter().map(|t| asked(t, helps)).collect();
        each.sort();
        each.dedup();
        if each.len() > 1 {
            each.retain(|e| e != super::short::LOOKED_UP);
        }
        out.append(&mut each);
    } else if timed {
        let what = if both {
            "the old version against the new"
        } else {
            "how long the program takes"
        };
        out.push(format!("timing {what}"));
    } else if both && (word("cmp") || word("diff")) {
        out.push("comparing the old version's output with the new one's".to_owned());
    }
    out.truncate(2);
    Some(out.join(" and ")).filter(|o| !o.is_empty())
}

// What `call` was for.
pub fn why(call: &Call, words: (&Scripts, &Helps)) -> String {
    let own = own_words(call).or_else(|| comment(call, words.0));
    let own = own.or_else(|| ran(call, words));
    let own = own.or_else(|| gathered(&call.command, words.0));
    own.unwrap_or_else(|| purpose(call, words.0))
}

// What a script written out in `command` reads, where an earlier script gathered it: that one's opening comment says what it holds.
fn gathered(command: &str, scripts: &Scripts) -> Option<String> {
    let words = command.split(|c: char| !(c.is_ascii_alphanumeric() || "-_./".contains(c)));
    let mut data = words.filter(|w| w.ends_with(".json") || w.ends_with(".jsonl"));
    data.find_map(|name| {
        let mut wrote = scripts.values().filter(|t| t.contains(file(name)));
        let about = wrote.find_map(|t| t.lines().skip(1).take(3).find_map(of_line))?;
        let about = about.trim_start_matches("running a script for this: ");
        let about = about.split(", ").next().unwrap_or(about);
        Some(format!(
            "working out figures from what a script gathered: {about}"
        ))
    })
}

// The kinds of file that a builder changes.
const ENDS: [&str; 8] = [".rs", ".mk", ".sh", ".toml", ".json", ".md", ".js", ".yml"];

// The files that `calls` changed, by their names, each once; one of a scratch folder is none.
pub fn changed<'a>(calls: &[&'a Call]) -> Vec<&'a str> {
    let mut out: Vec<&str> = Vec::new();
    for call in calls {
        let words = call
            .command
            .split(|c: char| !(c.is_ascii_alphanumeric() || "-_./".contains(c)));
        let named = words.filter(|w| ENDS.iter().any(|e| w.ends_with(e) && w.len() > e.len()));
        for name in named.filter(|w| !w.starts_with("/tmp/") && !w.starts_with("/ext/")) {
            if !out.iter().any(|o| file(o) == file(name)) {
                out.push(name);
            }
        }
    }
    out
}

// Whether the file `path` holds tests alone.
pub fn of_tests(path: &str) -> bool {
    path.ends_with("tests.rs") || path.contains("tests/")
}

// `names` as a sentence has them, those past the second counted.
pub fn listed(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [a] => short(a, 40),
        [a, b] => format!("{a} and {b}"),
        [a, b, more @ ..] => format!("{a}, {b} and {} more", more.len()),
    }
}
