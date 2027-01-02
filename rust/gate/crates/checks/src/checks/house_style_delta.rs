// PROCESS: HOUSE_STYLE_CORRECTED
// American spellings in what this change wrote: the delta's added lines and its untracked files. A moved line, a quotation, a code span,
// a line the base already held and a name (the guard's own `in_a_name`) are someone else's words, and are passed over. The word table is the
// guard's own. A run is recorded by `usage_log` under `USAGE_LOG_TOOL`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_base::diff::{Reader, Row};
use karo_hooks::guards::house_style_hooks::in_a_name;
use karo_records::features::lookup::PATTERN;
use karo_text::layout::WORKTREES;

use super::{git_text, git_z, Outcome};

pub(super) const USAGE_LOG_TOOL: &str = "check-house-style-delta";
const WORDS: &str =
    include_str!("../../../../../guard/shared/hooks/src/guards/house_style_words.tsv");
const EXEMPT_DIRS: [&str; 2] = ["/host-l7r-repo/", "/tests/hooks/fixtures/"];
// A directory of this name anywhere on a path holds other trees' copies of the files.
const TREE_DIRS: [&str; 1] = [WORKTREES];

// A pattern with no step limit (`karo_text::regex`). With a limit, a word-boundary pattern's search over a long line gives up with an
// `Err`, which `find_iter` repeats without advancing, so a `.flatten()` over it never ends: a one-line JSON file is enough to hang
// `make quick`. Every scan here therefore also ends at its first `Err`.
fn pattern(text: &str) -> Regex {
    karo_text::regex::build(text).unwrap()
}

// PROCESS: HOUSE_STYLE_CORRECTED.delta_fails_quick
fn british() -> Vec<&'static str> {
    WORDS
        .lines()
        .filter_map(|l| l.split('\t').next())
        .filter(|w| !w.is_empty())
        .collect()
}

// The files whose words are not this change's.
static EXEMPT_NAMES: LazyLock<[Regex; 3]> = LazyLock::new(|| {
    [
        // `mimetypes.tsv` is CPython's media-type table copied verbatim for the archive crate: a registered name such as
        // `application/vnd.piaccess.application-licence` is a quotation that keeps its own spelling.
        pattern(
            r"(^|/)(CLAUDE\.md|l7r-style\.md|house-style-hooks\.sh|test-house-style-hooks\.sh|house_style_cases\.rs|house_style_delta\.rs|house_style_delta/tests\.rs|test_guard_firing_log\.py|hm_house\.py|house_style_hooks\.rs|house_style_words\.tsv|l7r\.md|gm-request\.md|mimetypes\.tsv)$",
        ),
        // a request split into parts is still the GM's own words
        pattern(&[PATTERN, r"[^/]+/request(?:/[^/]+)?\.md$"].concat()),
        pattern(
            &[
                "(^|/)",
                PATTERN,
                r"[^/]+/measure/[^/]+_(?:cells_by_address|rows_raw)\.txt$",
            ]
            .concat(),
        ),
    ]
});

// PROCESS: HOUSE_STYLE_CORRECTED.rule_files_exempt
fn exempt_path(path: &str) -> bool {
    let slashed = format!("/{path}");
    EXEMPT_NAMES
        .iter()
        .any(|p| p.is_match(path).unwrap_or(false))
        || EXEMPT_DIRS.iter().any(|d| slashed.contains(d))
        || path
            .rsplit_once('/')
            .is_some_and(|(dirs, _)| dirs.split('/').any(|d| TREE_DIRS.contains(&d)))
}

const SPAN_TEXTS: &str = "```.*?```|`[^`]*`|「[^」]*」|『[^』]*』|“[^”]*”|<q(?:[^\\w>][^>]*)?>.*?</q>|<blockquote(?:[^\\w>][^>]*)?>.*?</blockquote>|<!--\\s*SOURCE: GM NOTES.*?<!--\\s*END SOURCE\\s*-->";
static SPANS: LazyLock<Regex> = LazyLock::new(|| pattern(&format!("(?si){SPAN_TEXTS}")));
// In prose a straight quote holds someone's words too.
static SPANS_AND_QUOTES: LazyLock<Regex> =
    LazyLock::new(|| pattern(&format!("(?si){SPAN_TEXTS}|{}", "\"[^\"\n]*\"")));

// The byte ranges of the whole file a house-style rule does not reach.
// PROCESS: HOUSE_STYLE_CORRECTED.quotations_held
fn exempt_spans(text: &str, path: &str) -> Vec<(usize, usize)> {
    let quoting =
        super::has_ext(path, "md") || super::has_ext(path, "html") || super::has_ext(path, "txt");
    let spans: &Regex = if quoting { &SPANS_AND_QUOTES } else { &SPANS };
    spans
        .find_iter(text)
        .map_while(Result::ok)
        .map(|m| (m.start(), m.end()))
        .collect()
}

// A line of a changed file, by the file, the line's number and its text.
type Lines = BTreeSet<(String, usize, String)>;

// The lines the change added to the tracked files `paths`: git is asked for the files with a word to report alone.
fn added_lines(root: &Path, base: &str, paths: &[&str]) -> Lines {
    let mut added = Lines::new();
    if paths.is_empty() {
        return added;
    }
    let top = ["diff", "-U0", "--no-renames", base, "--"];
    // each path as it is written, never a pattern
    let named: Vec<String> = paths.iter().map(|p| format!(":(literal){p}")).collect();
    let args: Vec<&str> = top
        .into_iter()
        .chain(named.iter().map(String::as_str))
        .collect();
    let (mut path, mut reader) = (String::new(), Reader::default());
    for raw in git_text(root, &args).split('\n') {
        match reader.read(raw) {
            Row::New(Some(name)) => name.clone_into(&mut path),
            Row::Added(line, text) => {
                added.insert((path.clone(), line, text.to_owned()));
            }
            _ => {}
        }
    }
    added
}

// PROCESS: GUESS
// The longest stretch of a line that git is asked for, in characters: one argument holds no more than 128 KiB, and a record's line can.
const ASKED: usize = 1_000;

// Those of `lines` that stand, whole but for their indent, in the tree the change began from: a moved line, and a copy, whose original is
// left in place. A text standing only inside a longer base line is not a line the base held. One search for them all: a search reads
// every file of the base, and one a line took 23 s over ten lines (534 T32).
// PROCESS: HOUSE_STYLE_CORRECTED.delta_fails_quick
fn held(root: &Path, base: &str, lines: &BTreeSet<&str>) -> BTreeSet<String> {
    if lines.is_empty() {
        return BTreeSet::new();
    }
    let mut args = vec!["grep", "-h", "-F"];
    for line in lines {
        let end = line
            .char_indices()
            .nth(ASKED)
            .map_or(line.len(), |(i, _)| i);
        args.extend(["-e", &line[..end]]);
    }
    args.push(base);
    git_text(root, &args)
        .lines()
        .map(str::trim)
        .filter(|l| lines.contains(l))
        .map(str::to_owned)
        .collect()
}

// The table by the first letter of each word, small or capital, so that a word of the text is held to the few that open as it does.
// PROCESS: HOUSE_STYLE_CORRECTED.delta_fails_quick
static BRITISH: LazyLock<Vec<Vec<&'static str>>> = LazyLock::new(|| {
    let opens = |w: &&str, byte: u8| w.as_bytes()[0] == byte.to_ascii_lowercase();
    let all = british();
    (0..=u8::MAX)
        .map(|byte| all.iter().copied().filter(|w| opens(w, byte)).collect())
        .collect()
});

fn is_british(word: &str) -> bool {
    let first = word.bytes().next().unwrap_or_default();
    let alike = &BRITISH[usize::from(first)];
    alike.iter().any(|b| word.eq_ignore_ascii_case(b))
}

// Where any British spelling of the guard's table stands in `text`, as a whole word in any case. Looked up word by word: the table as one
// pattern took about 200 of the engine's steps for each character of a line. The text is cut at its plain marks by its bytes, and a piece is
// read by characters only where it holds one past ASCII: every changed file is searched whole (534 T32).
fn british_in(text: &str) -> Vec<(usize, usize)> {
    let mark = |b: &u8| b.is_ascii() && !b.is_ascii_alphanumeric() && *b != b'_';
    let (mut at, mut out) = (0, Vec::new());
    for piece in text.as_bytes().split(mark) {
        let (from, to) = (at, at + piece.len());
        at = to + 1;
        if piece.is_ascii() {
            if is_british(&text[from..to]) {
                out.push((from, to));
            }
            continue;
        }
        for word in text[from..to].split(|c: char| !c.is_alphanumeric() && c != '_') {
            if is_british(word) {
                let start = word.as_ptr() as usize - text.as_ptr() as usize;
                out.push((start, start + word.len()));
            }
        }
    }
    out
}

// The files the change touches, each with whether git tracks it: those of its commits and its edits, and the new ones.
fn touched(root: &Path, base: &str) -> BTreeMap<String, bool> {
    let changed = ["diff", "--name-only", "--no-renames", "-z", base];
    let changed = git_z(root, &changed).unwrap_or_default();
    let new = karo_base::untracked::own(root, karo_base::untracked::under(root, &[]));
    let all = changed.into_iter().map(|p| (p, true));
    all.chain(new.into_iter().map(|p| (p, false)))
        .filter(|(p, _)| !exempt_path(p) && root.join(p).is_file())
        .collect()
}

// A British spelling in a line of a changed file, outside the quotations and the names.
struct Hit {
    path: String,
    line: usize,
    text: String,
    word: String,
}

// The hits of the whole file `path`, whoever wrote the line.
fn hits(root: &Path, path: &str) -> Vec<Hit> {
    let data = std::fs::read(root.join(path)).unwrap_or_default();
    let body = String::from_utf8_lossy(&data);
    if british_in(&body).is_empty() {
        return Vec::new();
    }
    // asked only when a word is found: on a Unicode file this pattern is the scan's whole cost
    let spans = std::cell::OnceCell::new();
    let (mut out, mut at) = (Vec::new(), 0);
    for (n, text) in body.split('\n').enumerate() {
        for (from, to) in british_in(text) {
            let exempt: &Vec<(usize, usize)> = spans.get_or_init(|| exempt_spans(&body, path));
            let quoted = exempt.iter().any(|(a, b)| (*a..*b).contains(&(at + from)));
            if !quoted && !in_a_name(text, from, to) {
                out.push(Hit {
                    path: path.to_owned(),
                    line: n + 1,
                    text: text.to_owned(),
                    word: text[from..to].to_owned(),
                });
            }
        }
        at += text.len() + 1;
    }
    out
}

// Every British spelling this change wrote, as `path:line: word`.
//
// THE WORDS FIRST, GIT AFTER (534 T32): against `main` a batch's whole diff is some 45 MB, and git wrote it, and this read it, for the few
// lines that hold a word. So the changed files themselves are searched, git is asked which lines of those with a hit were added, and the
// base is searched once, for what is then left.
// PROCESS: HOUSE_STYLE_CORRECTED.delta_fails_quick
fn findings(root: &Path) -> Vec<String> {
    let base = karo_gate_core::delta_base::of(root);
    let base = if base.is_empty() { "HEAD" } else { &base };
    let files = touched(root, base);
    let mut found: Vec<Hit> = files.keys().flat_map(|p| hits(root, p)).collect();
    let mut tracked: Vec<&str> = found.iter().map(|h| h.path.as_str()).collect();
    tracked.retain(|p| files[*p]);
    tracked.dedup();
    let added = added_lines(root, base, &tracked);
    found.retain(|h| !files[&h.path] || added.contains(&(h.path.clone(), h.line, h.text.clone())));
    let lines: BTreeSet<&str> = found.iter().map(|h| h.text.trim()).collect();
    let held = held(root, base, &lines);
    let left = found.iter().filter(|h| !held.contains(h.text.trim()));
    left.map(|h| {
        format!(
            "{}:{}: '{}' - CLAUDE.md: American spellings, project-wide",
            h.path, h.line, h.word
        )
    })
    .collect()
}

// The whole thing over a real git tree: a word this change wrote fires, a pre-existing line and a copied line do not.
// NAMES MAIN: a test's own repository
fn selftest() -> Outcome {
    let root = super::scratch("house-style");
    let git = |args: &[&str]| {
        let _ = karo_os::spawn::output(
            std::process::Command::new("git")
                .arg("-C")
                .arg(&root)
                .args(args),
        );
    };
    let write = |name: &str, text: &str| {
        let _ = std::fs::write(root.join(name), text);
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["config", "user.email", "x@y"]);
    git(&["config", "user.name", "x"]);
    write("base.md", "the pre-existing colour stays\n");
    git(&["add", "-A"]);
    git(&["commit", "-qm", "base"]);
    git(&[
        "update-ref",
        karo_project::text("refs/remotes/origin/{branches.main}"),
        "HEAD",
    ]);
    write("new.md", "a fresh centre here\n");
    write(
        "base.md",
        "the pre-existing colour stays\nan added behaviour line\n",
    );
    write("copied.md", "the pre-existing colour stays\n");
    let found = findings(&root);
    let _ = std::fs::remove_dir_all(&root);
    let has = |s: &str| found.iter().any(|x| x.contains(s));
    let spans = exempt_spans(
        "a `colour` span\n<blockquote>\nthe colour there\n</blockquote>\nplain colour\n",
        "docs/a.md",
    );
    Outcome::selftest(
        has("new.md:1")
            && has("base.md:2")
            && !has("base.md:1")
            && !has("copied.md")
            && british().len() > 40
            && spans.len() == 2
            && exempt_path("CLAUDE.md")
            // cut, so that the move of `specs/` leaves the paths it is asked of
            && exempt_path(concat!("specs", "/236-x/request.md"))
            && exempt_path(concat!("specs", "/483-x/request/01-x.md"))
            && !exempt_path("docs/a.md"),
        "check-house-style-delta selftest ok\n",
        format!("check-house-style-delta SELFTEST FAILED: {found:?}\n"),
    )
}

// `karo-gate check house-style-delta [ROOT]`.
pub(super) fn cli(args: &[String]) -> Outcome {
    if args.iter().any(|a| a == "--selftest") {
        return selftest();
    }
    let root = std::fs::canonicalize(
        args.first()
            .filter(|a| !a.starts_with("--"))
            .map_or(".", String::as_str),
    )
    .unwrap_or_default();
    let bad = findings(&root);
    if bad.is_empty() {
        return Outcome::out(String::new());
    }
    Outcome { stdout: format!("{}\n\nhouse style: {} British spelling(s) in what this change wrote. CLAUDE.md is project-wide - American spellings, hyphens only. A quotation of someone else's text keeps its own characters (GM 2026-09-06): put it inside 「」, “”, <q> or <blockquote>, or in a backtick span if the word is being NAMED rather than used.\n", bad.join("\n"), bad.len()), stderr: String::new(), code: 1 }
}

#[cfg(test)]
mod tests;
