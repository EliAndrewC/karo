// WHAT A COMMAND OF A BUILDER'S OWN WAS FOR (S3061), in the words nearest to why it ran. The GM, 2026-12-30: "something that is six whole
// minutes just described as running a script of its own is not helpful, and is in fact deeply confusing". Read in this order:
//
// 1. its `description`, which `docs/instructions/builder/common.md` asks of a command that will take over 30 s;
// 2. what it runs: a build, a profiler, a clock, a comparison, a make target ([`ran`]);
// 3. what the builder said in the same message, its "I'm ..." or "I'll ..." ([`clause`]): 1 command in 10 has one;
// 4. the opening comment of the command, or of the script it runs, where it says a piece of work ([`comment`]);
// 5. the kind of work, by a program's name or a script's text.
//
// A WRONG PURPOSE IS WORSE THAN A KIND OF WORK (S3083): a sentence beside a command that does not say "I'm" or "I'll" is about something else
// ("Restoring them comes first" named a wait of 229 s), and a comment that names a thing is a note of the builder's to itself.
//
// EACH IS READ AT A GLANCE ([`glance`]): some dozen words, no file and no code in it.
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way

use super::super::super::read::Call;
use super::calls::{bare, purpose, runs, targets, Scripts, CHECKS};
use super::names::Helps;
use super::short::asked;

// The words of one bullet.
// PROCESS: GUESS (the GM, 2026-12-30, of longer ones: "It puts too much on each individual bullet point")
pub const WORDS: usize = 12;

// `text` in at most [`WORDS`] words, ended where a clause of it does; none where no clause is so short, or where it holds a file's name or
// code, which tell a reader nothing.
pub fn glance(text: &str) -> Option<String> {
    let count = |t: &str| t.split_whitespace().count();
    let mut said = text.trim();
    if count(said) > WORDS {
        let ends = [
            ", ", "; ", ": ", " (", " and ", " so ", " with ", " to see ",
        ];
        let ends = ends.iter().flat_map(|e| said.match_indices(e)).map(|m| m.0);
        let short = ends.filter(|n| (3..=WORDS).contains(&count(&said[..*n])));
        said = &said[..short.max()?];
    }
    let code = |w: &str| {
        let w = w.trim_end_matches(['.', ',']);
        w.contains(['/', '_', '`', '<', '=', '{', '*', '$']) || ENDS.iter().any(|e| w.ends_with(e))
    };
    let plain = !said.is_empty() && !said.split_whitespace().any(code);
    plain.then(|| said.to_owned())
}

// `text` on one line, at most `long` letters, cut between words.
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
            _ => continue,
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
            found = glance(&format!("{verb} {}", on.join(" ")));
        }
    }
    found
}

// `said` with its first word, a plain verb, as work: "time both programs", timing both programs.
fn at_work(said: &str) -> String {
    let said = lowered(said);
    match said
        .split_once(' ')
        .filter(|(verb, _)| VERBS.contains(verb))
    {
        Some((verb, rest)) => format!("{} {rest}", ing(verb)),
        None => said,
    }
}

// The description that `call` carries.
fn described(call: &Call) -> Option<String> {
    glance(call.description.trim_end_matches('.')).map(|d| at_work(&d))
}

// The builder's own words for `call`: its description, else what it said beside it.
pub fn own_words(call: &Call) -> Option<String> {
    described(call).or_else(|| clause(&call.said))
}

// The plain verbs that open a comment which says what its script does, and no name of a thing.
const VERBS: [&str; 24] = [
    "time", "count", "compare", "measure", "run", "list", "check", "find", "build", "read",
    "restore", "show", "fix", "get", "look", "compile", "profile", "wait", "write", "try", "test",
    "search", "print", "see",
];

// What the comment `line` says a script is for; none where it is no comment, or says no piece of work.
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
    let said = at_work(&glance(text)?);
    let (first, _) = said.split_once(' ').filter(|(_, r)| r.contains(' '))?;
    first.ends_with("ing").then_some(said)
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
const CLOCKS: [&str; 6] = [
    "bin/time",
    "hyperfine",
    "perf stat",
    "perf_counter",
    "TIMEFORMAT",
    "getrusage",
];

// Two pieces of work as one name, the first alone where both are too much for one.
pub fn both(mut each: Vec<String>) -> Option<String> {
    let looks = |e: &String| e.starts_with("looking up");
    if each.iter().filter(|e| looks(e)).count() > 1 {
        each.retain(|e| !looks(e));
        each.insert(0, "looking things up in the project's records".to_owned());
    }
    each.truncate(2);
    let all = each.join(" and ");
    let short = all.split(' ').count() <= WORDS;
    Some(if short { all } else { each.swap_remove(0) }).filter(|s| !s.is_empty())
}

// What `call` ran, where its programs say it: the first two things of these, in the order that they are done.
fn ran(call: &Call, (scripts, helps): (&Scripts, &Helps)) -> Option<String> {
    let bare = bare(&call.command);
    let runs = runs(&bare);
    let mut held = String::new();
    for word in runs.iter().flat_map(|p| p.split_whitespace()) {
        held += scripts.get(file(word)).copied().unwrap_or_default();
    }
    let mut text = runs.join("\n") + &held;
    // `sed 's/6/3/' turns.py > turns2.py; python3 turns2.py`: a script made of another is told as that one
    if text.len() <= runs.join("\n").len() {
        let named = bare.split_whitespace().filter(|w| w.contains('.'));
        text.extend(named.filter_map(|w| scripts.get(file(w))).copied());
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
    // `time ./x`, and no `import time` or `time = 3`
    let starts = [&bare, &text]
        .into_iter()
        .flat_map(|t| t.split(['\n', ';', '&', '|', '(', '{']));
    let clocked = |p: &str| {
        let on = p.trim_start().strip_prefix("time ");
        on.is_some_and(|on| !on.trim_start().starts_with('='))
            || CLOCKS.iter().any(|c| p.contains(c))
    };
    let mut timings = starts.filter(|p| clocked(p)).peekable();
    // a program written out in the command holds its own clock
    let handed = bare.contains("- <<") && CLOCKS.iter().any(|c| call.command.contains(c));
    let timed = timings.peek().is_some() || handed;
    // a `make` beside another program's timing is not what was timed
    let made_timed = timings.any(|p| p.contains("make "));
    let two = [&text, &call.command]
        .iter()
        .any(|t| t.contains("old") && t.contains("new"))
        || word("before") && word("after");
    let mut out: Vec<String> = Vec::new();
    if ["-mut.", "mutant", "mutat"]
        .iter()
        .any(|w| text.contains(w))
    {
        return Some("putting faults in, to see the tests catch them".to_owned());
    }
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
    if let Some(target) = made.first().filter(|_| made_timed || changed) {
        let its = if changed { "its changed " } else { "" };
        let verb = if timed { "timing" } else { "trying" };
        let on = if timed { "" } else { " on the real project" };
        out.push(format!("{verb} {its}'make {target}'{on}"));
    } else if timed {
        // what was timed says more than what was asked beside it
        let what = if two {
            "the old version against the new"
        } else {
            "how long the program takes"
        };
        out.push(format!("timing {what}"));
    } else if !made.is_empty() {
        let mut each: Vec<String> = made.iter().map(|t| asked(t, helps)).collect();
        each.sort();
        each.dedup();
        if each.len() > 1 {
            each.retain(|e| e != super::short::LOOKED_UP);
        }
        out.append(&mut each);
    } else if two && (word("cmp") || word("diff")) {
        out.push("comparing the old version's output with the new one's".to_owned());
    }
    // a script that asks for makes is for them: a word of its text, `git` in a guard's reason, told a hand-in as a look at the history
    if out.is_empty() {
        for target in targets(&held) {
            let said = asked(&target, helps);
            if !out.contains(&said) {
                out.push(said);
            }
        }
    }
    both(out)
}

// What `call` was for.
pub fn why(call: &Call, words: (&Scripts, &Helps)) -> String {
    let own = described(call).or_else(|| ran(call, words));
    let own = own.or_else(|| clause(&call.said));
    let own = own.or_else(|| comment(call, words.0));
    own.unwrap_or_else(|| purpose(call, words.0))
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
