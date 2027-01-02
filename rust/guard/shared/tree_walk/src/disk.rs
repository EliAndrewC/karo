// PROCESS: SHELL_COMMAND_CHECKED_FIRST.whole_disk
// Whether a program with its words searches the whole disk: asked of a command before it runs by the guard (`shell_check_hooks/disk_walk.rs`)
// and of a running process by the memory sampler (`measure_sampler`'s `leftover.rs`).

// PROCESS: SHELL_COMMAND_CHECKED_FIRST.whole_disk
// PROCESS: GUESS - a knob: the deepest search from `/` that passes.
pub const SHALLOW: usize = 2;

// The long options of `grep`, `rg`, `du` and `pkill` that take the next word as their value where no `=` gives it.
const LONG_VALUED: [&str; 16] = [
    "--regexp",
    "--file",
    "--max-count",
    "--context",
    "--after-context",
    "--before-context",
    "--include",
    "--exclude",
    "--exclude-dir",
    "--glob",
    "--iglob",
    "--type",
    "--type-not",
    "--max-depth",
    "--threads",
    "--signal",
];

// A command's options, each with its value or "", and its operands.
#[derive(Default)]
pub struct Given {
    pub options: Vec<(String, String)>,
    pub operands: Vec<String>,
}

impl Given {
    // `words` read, `short` the one-letter options that take a value.
    #[must_use]
    pub fn of(words: &[String], short: &str) -> Given {
        let mut out = Given::default();
        let mut words = words.iter();
        while let Some(w) = words.next() {
            if w == "--" {
                out.operands.extend(words.by_ref().cloned());
            } else if w.starts_with("--") {
                let (name, value) = w.split_once('=').unwrap_or((w.as_str(), ""));
                let next = LONG_VALUED.contains(&w.as_str()).then(|| words.next());
                let value = next.flatten().map_or(value, String::as_str);
                out.options.push((name.to_owned(), value.to_owned()));
            } else if let Some(flags) = w.strip_prefix('-').filter(|f| !f.is_empty()) {
                // the letters before the first that takes a value; its value is the rest of the word, or else the next word
                let at = flags.find(|c| short.contains(c));
                let (plain, valued) = flags.split_at(at.unwrap_or(flags.len()));
                let bare = plain.chars().map(|c| (c.to_string(), String::new()));
                out.options.extend(bare);
                let mut valued = valued.chars();
                if let Some(c) = valued.next() {
                    let rest = Some(valued.as_str().to_owned()).filter(|r| !r.is_empty());
                    let value = rest.or_else(|| words.next().cloned()).unwrap_or_default();
                    out.options.push((c.to_string(), value));
                }
            } else {
                out.operands.push(w.clone());
            }
        }
        out
    }

    #[must_use]
    pub fn has(&self, names: &[&str]) -> bool {
        let named = |(n, _): &(String, String)| names.contains(&n.as_str());
        self.options.iter().any(named)
    }

    // The places a search command names: its operands past its pattern, where no option gave the pattern.
    fn places(&self) -> &[String] {
        let pattern = usize::from(!self.has(&["e", "f", "--regexp", "--file", "--files"]));
        self.operands.get(pattern..).unwrap_or_default()
    }
}

fn shallow(depth: &str) -> bool {
    depth.parse::<usize>().is_ok_and(|d| d <= SHALLOW)
}

// Whether `place` is the root or everything in it (`/`, `//`, `/.`, `/*`), `at_root` where the shell stands in `/`.
#[must_use]
pub fn is_root(place: &str, at_root: bool) -> bool {
    let dir = place.strip_suffix('*').unwrap_or(place);
    dir.split('/').all(|part| matches!(part, "" | ".")) && (place.starts_with('/') || at_root)
}

// Whether any of `places` is the root; a command that names none searches where the shell stands.
fn any_root(places: &[String], at_root: bool) -> bool {
    if places.is_empty() {
        return at_root;
    }
    places.iter().any(|p| is_root(p, at_root))
}

// Whether a `find` with words `rest` walks the root: its places stand before its first test, past the options that come first. A session's
// shell runs `find` as `bfs -S dfs -regextype findutils-default ...`, so those two are passed with their values.
fn find_walks(rest: &[String], at_root: bool) -> bool {
    let depth = rest.iter().skip_while(|w| *w != "-maxdepth").nth(1);
    if depth.is_some_and(|d| shallow(d)) {
        return false;
    }
    let mut words = rest.iter().peekable();
    while let Some(w) = words.peek() {
        let valued = matches!(w.as_str(), "-S" | "-regextype");
        if !valued && !matches!(w.as_str(), "-H" | "-L" | "-P") && !w.starts_with("-O") {
            break;
        }
        words.nth(usize::from(valued));
    }
    let places = words.take_while(|w| !w.starts_with(['-', '(', '!']));
    any_root(&places.cloned().collect::<Vec<_>>(), at_root)
}

// Whether the program `name` with words `rest` searches the whole disk, `at_root` where it stands in `/`. `ugrep` is the `grep` of a
// session's shell.
#[must_use]
pub fn walks(name: &str, rest: &[String], at_root: bool) -> bool {
    match name {
        "find" | "bfs" => find_walks(rest, at_root),
        "du" => any_root(&Given::of(rest, "dBtX").operands, at_root),
        "grep" | "egrep" | "fgrep" | "ugrep" => {
            let given = Given::of(rest, "efmABCdD");
            let recursive = given.has(&["r", "R", "--recursive", "--dereference-recursive"]);
            recursive && any_root(given.places(), at_root)
        }
        "rg" => {
            let given = Given::of(rest, "efmABCdgjMtTEr");
            let deep = |(n, v): &(String, String)| {
                !(matches!(n.as_str(), "d" | "--max-depth") && shallow(v))
            };
            given.options.iter().all(deep) && given.places().iter().any(|p| is_root(p, at_root))
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::walks;

    fn said(cmd: &str, at_root: bool) -> bool {
        let words: Vec<String> = cmd.split(' ').map(str::to_owned).collect();
        walks(&words[0], &words[1..], at_root)
    }

    // Asserts SHELL_COMMAND_CHECKED_FIRST.whole_disk.
    // Would catch a search unseen in the words that a session's shell gives its own `find` and `grep`; the other forms are tested by the guard.
    #[test]
    fn a_search_is_read_as_a_session_s_shell_runs_it() {
        let bfs = "bfs -S dfs -regextype findutils-default";
        assert!(said(&format!("{bfs} -L / -name x"), false));
        assert!(said(&format!("{bfs} -name x"), true));
        assert!(said("ugrep -G --hidden --exclude-dir=.git -rn x /", false));
        assert!(!said(&format!("{bfs} /karo -name x"), false));
        assert!(!said(&format!("{bfs} / -maxdepth 2 -name x"), false));
        assert!(!said("ugrep -G x /", false));
        assert!(!said("ls /", true));
    }

    // PROCESS: COVERAGE_FLOOR_FULL.own_lines_own_tests
    // Asserts COVERAGE_FLOOR_FULL.own_lines_own_tests.
    // Catches a root missed, or found where none is searched, behind `--`, a long option's value or a short option's.
    // Asserts SHELL_COMMAND_CHECKED_FIRST.whole_disk.
    #[test]
    fn an_options_value_is_no_place_searched() {
        for walked in [
            "grep -r -- x /",
            "grep -r --regexp x /",
            "grep -re x /",
            "rg x /",
            "rg -d9 x /",
        ] {
            assert!(said(walked, false), "{walked}");
        }
        for passed in [
            "grep -r --regexp / /karo",
            "grep -re / /karo",
            "rg -d 1 x /",
            "rg --max-depth=1 x /",
            "rg x /karo",
        ] {
            assert!(!said(passed, false), "{passed}");
        }
    }
}
