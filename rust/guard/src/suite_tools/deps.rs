// PROCESS: HOOK_SUITES_RUN_BY_CHANGE.affected_alone
// PROCESS: HOOK_SUITES_RUN_BY_CHANGE.derived_from_code
//
// `karo-guard deps`: what each guard suite depends on, derived transitively. The failure that matters is UNDER-running: a derivation
// that misses a dependency skips a suite a change has broken and reports green, while over-running is merely slow, so every doubtful
// edge here counts as a dependency.
//
// A reference is a file NAME standing in another file's CODE: comments and docstrings are mentions, not dependencies (a guard says
// "detection lives in X" in prose, which would make every guard depend on every helper). A Python import never writes the extension,
// so a stem counts where it is imported.
//
// `sync-with-main.sh` alone is held to every file of scripts/ and the Makefile: its suite copies them into the trees its fixtures build
// and resolves script paths there at run time, an edge no static reader follows. A suite's read of the real tree by `$HERE/../../<path>`
// outside the index is held by its path, and a make it starts on that tree by the Makefile (`own/tree_root.rs`). A suite that reads the whole scripts directory derives to it by its own code (`globs_tree`),
// matched as the code writes it, not as prose describes it.

use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::LazyLock;

use fancy_regex::Regex;

use crate::suite_tools::pylex;
use karo_base::sha256;
use karo_hooks::protocol::Reply;
use karo_text::py_text::lines_kept;

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

fn found(pattern: &Regex, text: &str) -> bool {
    pattern.is_match(text).unwrap_or(false)
}

// PROCESS: HOOK_SUITES_RUN_BY_CHANGE.doubt_runs_it
const HELD_WHOLE_TREE: &str = "sync-with-main.sh";
// The registry of the tools that record their runs, which the gate run in that suite's fixtures reads.
const REGISTRY: &str = "rust/gate/crates/checks/tool-registry.json";
// A suite that drives `karo-guard` tests the binary built from these, and the program of the project's own guards, which
// its names place: the name index over scripts/ and tests/hooks/ never sees them.
const RUST_GUARD: &[&str] = &[
    "rust/guard",
    "rust/gate",
    "rust/Cargo.toml",
    "rust/Cargo.lock",
];

static GLOB_TUPLE: LazyLock<Regex> =
    LazyLock::new(|| re(r#""scripts"\s*,\s*\(\s*"\*\.sh"\s*,\s*"\*\.py""#));
// A suite's read of the real tree by its own directory (`$HERE` is `tests/hooks/` in every suite): `cp "$HERE/../../.tooling/affects.json"`.
static REAL_TREE_READ: LazyLock<Regex> =
    LazyLock::new(|| re(r"\$\{?HERE\}?/\.\./\.\./([A-Za-z0-9_.][A-Za-z0-9_./-]*)"));
fn walk_into(dir: &Path, deep: bool, keep: &dyn Fn(&str) -> bool, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            if deep {
                walk_into(&path, deep, keep, out);
            }
        } else if keep(&entry.file_name().to_string_lossy()) {
            out.push(path);
        }
    }
}

fn every_file(under: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    walk_into(under, true, &|_| true, &mut out);
    out.sort();
    out
}

// The file with its comments and, for Python, its docstrings removed.
fn strip(name: &str, raw: &str) -> String {
    let plain = |l: &str| {
        l.trim_end_matches([
            '\n', '\r', '\x0b', '\x0c', '\x1c', '\x1d', '\x1e', '\u{85}', '\u{2028}', '\u{2029}',
        ])
        .to_owned()
    };
    let lines: Vec<String> = lines_kept(raw).into_iter().map(plain).collect();
    let dropped = if suffix(name) == "py" {
        pylex::read(raw)
            .map(|f| f.docstring_lines)
            .unwrap_or_default()
    } else {
        BTreeSet::new()
    };
    let kept = lines
        .iter()
        .enumerate()
        .filter(|(i, _)| !dropped.contains(&(i + 1)))
        .map(|(_, l)| l);
    let code = kept
        .filter(|l| !l.trim_start().starts_with('#'))
        .map(|l| l.split(" #").next().unwrap_or_default());
    code.collect::<Vec<_>>().join("\n")
}

fn suffix(name: &str) -> &str {
    name.rsplit_once('.').map_or("", |(_, e)| e)
}

fn suite_of(guard: &str) -> String {
    format!(
        "test-{}",
        guard
            .strip_suffix(".py")
            .map_or_else(|| guard.to_owned(), |g| format!("{g}.sh"))
    )
}

// What `work` makes of the file `name`, made at the first ask and kept.
fn once<T: ?Sized>(
    kept: &RefCell<HashMap<String, Rc<T>>>,
    name: &str,
    work: impl FnOnce() -> Rc<T>,
) -> Rc<T> {
    if let Some(made) = kept.borrow().get(name) {
        return Rc::clone(made);
    }
    let made = work();
    kept.borrow_mut().insert(name.to_owned(), Rc::clone(&made));
    made
}

// The tree a derivation reads, its name index built once.
pub struct Tree {
    root: PathBuf,
    here: PathBuf,
    scripts: PathBuf,
    index: Vec<(String, PathBuf)>,
    paths: HashMap<String, PathBuf>,
    shared: Vec<String>,
    imports: Regex,
    texts: RefCell<HashMap<String, Rc<str>>>,
    // Each file's code and the helpers it names, worked out once: most suites reach the same files.
    codes: RefCell<HashMap<String, Rc<str>>>,
    refs: RefCell<HashMap<String, Rc<[String]>>>,
    // The Rust sources `RUST_GUARD` names, listed once a run, and their bytes' digest, hashed once.
    rust_files: OnceCell<Vec<PathBuf>>,
    rust_digest: OnceCell<String>,
}

impl Tree {
    // The index over `scripts/`, `tests/hooks/` and the root `Makefile` at `root`, one entry a basename: a name identifies one file, and
    // one that stands twice is settled below.
    #[must_use]
    pub fn at(root: &Path) -> Self {
        let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
        let (here, scripts) = (root.join("tests/hooks"), root.join("scripts"));
        let mut files = Vec::new();
        walk_into(
            &scripts,
            true,
            &|n| suffix(n) == "sh" || suffix(n) == "py" || suffix(n) == "txt",
            &mut files,
        );
        walk_into(
            &here,
            false,
            &|n| suffix(n) == "sh" || suffix(n) == "py",
            &mut files,
        );
        files.retain(|p| !p.components().any(|c| c.as_os_str() == "__pycache__"));
        // the root Makefile too: a suite that drives make targets names it in its code, and would otherwise stay fresh and unrun after
        // an edit of the Makefile alone; its pieces stand beside it, each reached through the Makefile's own include line
        files.extend(
            karo_text::makefile::files(&root)
                .iter()
                .map(|p| root.join(p))
                .filter(|p| p.is_file()),
        );
        files.sort();
        let name_of = |p: &PathBuf| {
            p.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default()
        };
        // A name kept twice (a forwarder under scripts/hooks/ and its suite's link) keeps its first place and its last path.
        let named: Vec<(String, PathBuf)> = files.iter().map(|p| (name_of(p), p.clone())).collect();
        let paths: HashMap<String, PathBuf> = named.iter().cloned().collect();
        let mut seen = HashSet::new();
        let index: Vec<(String, PathBuf)> = named
            .iter()
            .filter(|(n, _)| seen.insert(n.clone()))
            .map(|(n, _)| (n.clone(), paths[n].clone()))
            .collect();
        let helper = |(n, p): &(String, PathBuf)| {
            let parent = p.parent().unwrap_or(p);
            parent != scripts
                && parent != scripts.join("hooks")
                && !n.starts_with("test-")
                && !n.ends_with("-gate.sh")
        };
        let mut shared: BTreeSet<String> = index
            .iter()
            .filter(|e| helper(e))
            .map(|(n, _)| n.clone())
            .collect();
        shared.extend(["hookrun.sh".to_owned()]);
        let shared: Vec<String> = shared.into_iter().collect();
        let mut stems: Vec<String> = shared
            .iter()
            .filter_map(|h| h.strip_suffix(".py"))
            .map(|s| fancy_regex::escape(s).into_owned())
            .collect();
        stems.sort_by_key(|s| std::cmp::Reverse(s.len()));
        let imports = re(&format!(
            r"(?:^|\n)\s*(?:from|import)\s+({})\b",
            stems.join("|")
        ));
        Self {
            root,
            here,
            scripts,
            index,
            paths,
            shared,
            imports,
            texts: RefCell::new(HashMap::new()),
            codes: RefCell::new(HashMap::new()),
            refs: RefCell::new(HashMap::new()),
            rust_files: OnceCell::new(),
            rust_digest: OnceCell::new(),
        }
    }

    fn text(&self, name: &str) -> Rc<str> {
        once(&self.texts, name, || {
            let path = self
                .paths
                .get(name)
                .cloned()
                .unwrap_or_else(|| self.here.join(name));
            std::fs::read_to_string(path).unwrap_or_default().into()
        })
    }

    fn code(&self, name: &str) -> Rc<str> {
        once(&self.codes, name, || strip(name, &self.text(name)).into())
    }

    fn globs_tree(&self, name: &str) -> bool {
        let code = self.code(name);
        let body = if code.is_empty() {
            self.text(name)
        } else {
            code
        };
        body.contains("scripts/*.sh") || body.contains("scripts/*.py") || found(&GLOB_TUPLE, &body)
    }

    // The shared helpers `body` references, itself excluded.
    fn refs(&self, name: &str, body: &str) -> Vec<String> {
        let imported: HashSet<&str> = self
            .imports
            .captures_iter(body)
            .map_while(Result::ok)
            .filter_map(|c| c.get(1))
            .map(|m| m.as_str())
            .collect();
        let wanted = |h: &&String| {
            h.as_str() != name
                && (body.contains(h.as_str())
                    || h.strip_suffix(".py").is_some_and(|s| imported.contains(s)))
        };
        self.shared.iter().filter(wanted).cloned().collect()
    }

    // Every shared helper reachable from `seeds`, through helpers: a dependency reached only through another helper still counts.
    fn closure(&self, seeds: Vec<String>) -> BTreeSet<String> {
        self.closure_past(seeds, &|_| false)
    }

    // The same, no helper that `skipped` takes followed or held.
    fn closure_past(&self, seeds: Vec<String>, skipped: &dyn Fn(&str) -> bool) -> BTreeSet<String> {
        let (mut seen, mut stack) = (BTreeSet::new(), seeds);
        while let Some(name) = stack.pop() {
            if !skipped(&name) && seen.insert(name.clone()) {
                let refs = once(&self.refs, &name, || {
                    self.refs(&name, &self.code(&name)).into()
                });
                stack.extend(refs.iter().filter(|h| !seen.contains(*h)).cloned());
            }
        }
        seen
    }

    // The code of the files of `tests/hooks/` that `guard`'s suite runs, reached through such files alone: a helper that only a script names
    // is not run by the suite, and the harness reads the root for itself.
    fn ran(&self, guard: &str) -> Vec<Rc<str>> {
        let in_tests = |n: &str| self.paths.get(n).is_some_and(|p| p.starts_with(&self.here));
        // a guard's name there is a link to the harness's shim
        let harness = |n: &str| {
            let at = self.paths.get(n).and_then(|p| p.canonicalize().ok());
            at.is_some_and(|p| own::HARNESS.iter().any(|h| p.ends_with(h)))
        };
        self.closure_past(vec![guard.to_owned(), suite_of(guard)], &|n| {
            !in_tests(n) || harness(n)
        })
        .iter()
        .map(|n| self.code(n))
        .collect()
    }

    // The Makefile, and what is reached through it, put in `names` where `guard`'s suite may start a make on the tree's own and never names it
    // (`make -C "$ROOT" x`). Asked only where they lack it: `runs_make` takes some 0.1 s a suite.
    fn hold_unnamed_make(&self, guard: &str, names: &mut BTreeSet<String>) {
        if !names.contains("Makefile") && own::tree_root::runs_make(&self.ran(guard)) {
            names.extend(self.closure(vec!["Makefile".to_owned()]));
        }
    }

    // The names whose contents are this suite's freshness key, sorted for a stable hash.
    #[must_use]
    pub fn deps_for(&self, guard: &str) -> Vec<String> {
        let suite = suite_of(guard);
        if guard == HELD_WHOLE_TREE {
            // Its suite copies scripts/ whole into its fixtures and the Makefile beside them, and reads no other suite, so it is held to
            // those and its own closure: held to tests/hooks/ too, an edit of any suite would move its key, and the correctness tier,
            // which leaves it unrun then, would write no hooks stamp. Every file of scripts/ is held, not the index's .sh, .py and .txt
            // alone, since scripts/hooks/karo-hook has no extension; one the index does not name is named by its path. The registry of
            // tools is held beside them, which the gate it runs there reads.
            let makefile = self.root.join("Makefile");
            let mut held: BTreeSet<String> = self
                .index
                .iter()
                .filter(|(_, p)| *p == makefile)
                .map(|(n, _)| n.clone())
                .collect();
            let indexed: HashMap<&PathBuf, &String> =
                self.index.iter().map(|(n, p)| (p, n)).collect();
            for path in every_file(&self.scripts) {
                if !path.components().any(|c| c.as_os_str() == "__pycache__") {
                    held.insert(
                        indexed
                            .get(&path)
                            .map_or_else(|| self.rel(&path), |n| (*n).clone()),
                    );
                }
            }
            if self.root.join(REGISTRY).exists() {
                held.insert(REGISTRY.to_owned());
            }
            held.extend(self.closure(vec![guard.to_owned(), suite]));
            let reads = self.real_reads(&held);
            held.extend(reads);
            return held.into_iter().collect();
        }
        if self.globs_tree(guard) || self.globs_tree(&suite) {
            let all: BTreeSet<String> = self.index.iter().map(|(n, _)| n.clone()).collect();
            return all.into_iter().collect();
        }
        let mut names = self.closure(vec![guard.to_owned(), suite]);
        self.hold_unnamed_make(guard, &mut names);
        let reads = self.real_reads(&names);
        names.extend(reads);
        names.into_iter().collect()
    }

    // The files of the real tree outside the index that the suites among `names` read by `$HERE/../../<path>`
    // (test-feature-approval-hooks.sh copies .tooling/affects.json into a fixture), each named by its repository path; a directory, a path that
    // climbs out, and one the index names already (its own entry holds it) are left out.
    fn real_reads(&self, names: &BTreeSet<String>) -> BTreeSet<String> {
        let indexed: HashSet<&PathBuf> = self.index.iter().map(|(_, p)| p).collect();
        let mut out = BTreeSet::new();
        for name in names {
            if self.paths.get(name).and_then(|p| p.parent()) != Some(self.here.as_path()) {
                continue;
            }
            let code = self.code(name);
            for found in REAL_TREE_READ.captures_iter(&code).map_while(Result::ok) {
                let rel = found
                    .get(1)
                    .map_or("", |m| m.as_str())
                    .trim_end_matches(['/', '.']);
                let at = self.root.join(rel);
                let climbs = rel.split('/').any(|c| c == "..");
                if !rel.is_empty() && !climbs && !at.is_dir() && !indexed.contains(&at) {
                    out.insert(rel.to_owned());
                }
            }
        }
        out
    }

    // Where a key's name lives: an indexed file by its name, a real-tree read or an unindexed scripts/ file by its repository path.
    fn path_of(&self, name: &str) -> Option<PathBuf> {
        self.paths
            .get(name)
            .cloned()
            .or_else(|| name.contains('/').then(|| self.root.join(name)))
    }

    // The repository-relative paths of the shell sources that choose `guard`'s suite at the correctness tier: those its key holds in `make
    // hooks-test`, its own derivation's and each of its shards' (`test-<stem>.<k>.sh`, keyed beside it), the Rust sources apart, as
    // `pick_deps` reads them.
    pub(super) fn pick_paths(&self, guard: &str) -> Vec<String> {
        self.names_by(guard, &|g| self.pick_deps(g))
            .iter()
            .filter_map(|n| self.path_of(n))
            .map(|p| self.rel(&p))
            .collect()
    }

    // `deps_for` as the tier reads it: the Makefile and what is reached through it alone left out where the suite cannot read the tree's
    // own, and the files it names by the tree's root put in. What it reads is asked of the files it runs (`ran`).
    fn pick_deps(&self, guard: &str) -> Vec<String> {
        let suite = suite_of(guard);
        if guard == HELD_WHOLE_TREE || self.globs_tree(guard) || self.globs_tree(&suite) {
            return self.deps_for(guard);
        }
        let ran = self.ran(guard);
        let (makefile, named) = own::tree_root::reads(&ran);
        let folder = |p: &String| p.starts_with("scripts") && self.root.join(p).is_dir();
        let held = makefile || named.iter().any(folder);
        let make = |n: &str| !held && (n == "Makefile" || n.ends_with(".mk"));
        let mut names = self.closure_past(vec![guard.to_owned(), suite], &make);
        if makefile {
            self.hold_unnamed_make(guard, &mut names);
        }
        names.extend(self.real_reads(&names));
        let indexed = |p: &String| self.index.iter().any(|(_, at)| *at == self.root.join(p));
        let is_file = |p: &String| p.contains('/') && self.root.join(p).is_file();
        names.extend(named.into_iter().filter(|p| is_file(p) && !indexed(p)));
        names.into_iter().collect()
    }

    // The names `guard`'s key is made of, its shards' among them.
    fn key_names(&self, guard: &str) -> BTreeSet<String> {
        self.names_by(guard, &|g| self.deps_for(g))
    }

    // The names of the files of `guard`'s suite: the whole one, and each shard.
    fn suite_files(&self, guard: &str) -> Vec<String> {
        let stem = own::stem(guard);
        let names = self.index.iter().map(|(n, _)| n);
        names.filter(|n| own::suite_of(n, stem)).cloned().collect()
    }

    // What `deps` says of `guard` and of each shard of its suite.
    fn names_by(&self, guard: &str, deps: &dyn Fn(&str) -> Vec<String>) -> BTreeSet<String> {
        let whole = suite_of(guard);
        let mut names: BTreeSet<String> = deps(guard).into_iter().collect();
        for shard in self.suite_files(guard).iter().filter(|n| **n != whole) {
            names.extend(deps(shard));
        }
        names
    }

    // Every guard with a suite in `tests/hooks/`, named by the suite, a split one once. `make hooks-test` refuses a suite its roster
    // does not run, so these are the roster's names with no second list to keep.
    fn suites(&self) -> BTreeSet<String> {
        self.index
            .iter()
            .filter(|(_, p)| p.parent() == Some(self.here.as_path()))
            .filter_map(|(n, _)| n.strip_prefix("test-")?.strip_suffix(".sh"))
            .map(|stem| match stem.rsplit_once('.') {
                Some((whole, k)) if k.bytes().all(|b| b.is_ascii_digit()) => format!("{whole}.sh"),
                _ => format!("{stem}.sh"),
            })
            .collect()
    }

    fn drives_rust(&self, guard: &str) -> bool {
        let words = format!("{}{}", self.text(guard), self.text(&suite_of(guard)));
        words.contains("karo-guard") || words.contains("karo-gate")
    }

    fn rust_files(&self) -> &[PathBuf] {
        self.rust_files.get_or_init(|| {
            let mut found: Vec<PathBuf> = RUST_GUARD
                .iter()
                .copied()
                .chain(karo_paths::guard_files::own_folders())
                .flat_map(|r| {
                    let at = self.root.join(r);
                    if at.is_file() {
                        vec![at]
                    } else {
                        every_file(&at)
                    }
                })
                .filter(|q| q.is_file())
                .collect();
            found.sort();
            found
        })
    }

    fn rust_inputs(&self, guard: &str) -> Vec<PathBuf> {
        if self.drives_rust(guard) {
            self.rust_files().to_vec()
        } else {
            Vec::new()
        }
    }

    // The Rust sources hashed once a run: nearly every suite drives a binary, and hashing the same megabytes of sources into each one's
    // key would take seconds before any suite ran. Their digest stands in for their bytes, so any byte of them still moves every such
    // key.
    fn rust_digest(&self) -> &str {
        self.rust_digest.get_or_init(|| {
            let mut data = Vec::new();
            for path in self.rust_files() {
                data.extend(std::fs::read(path).unwrap_or_default());
            }
            sha256::hex(&data)
        })
    }

    // The suite's key: its dependencies' bytes in `deps_for` order, a missing one skipped, then the Rust sources' digest where it
    // drives a binary; sha256's first 16 hex digits.
    #[must_use]
    pub fn key_for(&self, guard: &str) -> String {
        let mut data = Vec::new();
        for name in self.deps_for(guard) {
            if let Some(path) = self.path_of(&name).filter(|p| p.is_file()) {
                data.extend(std::fs::read(path).unwrap_or_default());
            }
        }
        if self.drives_rust(guard) {
            data.extend(self.rust_digest().as_bytes());
        }
        sha256::hex(&data)[..16].to_owned()
    }

    fn rel(&self, path: &Path) -> String {
        path.strip_prefix(&self.root)
            .unwrap_or(path)
            .to_string_lossy()
            .into_owned()
    }

    fn roster(&self) -> Vec<String> {
        let mut hooks = Vec::new();
        walk_into(
            &self.scripts.join("hooks"),
            false,
            &|n| n.ends_with("-hooks.sh"),
            &mut hooks,
        );
        let mut names: Vec<String> = hooks
            .iter()
            .filter_map(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .collect();
        names.sort();
        names.extend(["review-gate.sh", "karo-gate.sh", "sync-with-main.sh"].map(str::to_owned));
        names
    }

    fn keys(&self, guards: &[String]) -> String {
        guards
            .iter()
            .map(|g| {
                format!(
                    "{g} {}
",
                    self.key_for(g)
                )
            })
            .collect::<Vec<_>>()
            .concat()
    }
}

// The tree a tool works on: the wrapper's `KARO_GUARD_TREE`, else this directory.
#[must_use]
pub fn tool_root() -> PathBuf {
    std::env::var("KARO_GUARD_TREE").map_or_else(
        |_| std::env::current_dir().unwrap_or_default(),
        PathBuf::from,
    )
}

// `karo-guard deps`: `--all`, `--check` ([`check`]), `--keys <guard>...`, `--own <changed-paths file> <guard>...` ([`own`]), `--deps <guard>`, or `<guard>`'s
// key.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    answer(&Tree::at(&tool_root()), args)
}

pub(crate) fn answer(tree: &Tree, args: &[String]) -> Reply {
    let say = |stdout: String| Reply {
        stdout,
        stderr: String::new(),
        code: 0,
    };
    let flag = args.first().map_or("", String::as_str);
    match (flag, args.len()) {
        ("--all", _) => say(tree.keys(&tree.roster())),
        ("--check", 1) if !check::ours(tree) => {
            say("deps --check: not the tools' own tree, whose suites alone it asks about\n".to_owned())
        }
        ("--check", 1) => {
            let bad = check::problems(tree);
            let n = bad.len();
            let stderr: String = bad.iter().fold(String::new(), |mut folded, b| { let _ = writeln!(folded, "deps --check: {b}"); folded });
            if n > 0 {
                return Reply { stdout: String::new(), stderr, code: 1 };
            }
            say(format!("deps --check: the {} files indexed are followed as the suites read them\n", tree.index.len()))
        }
        ("--keys", 2..) => say(tree.keys(&args[1..])),
        ("--own", 2..) => own::cli(tree, &args[1], &args[2..]),
        ("--deps", 2..) => {
            let named = tree
                .deps_for(&args[1])
                .into_iter()
                .filter_map(|n| tree.path_of(&n).map(|p| tree.rel(&p)));
            let deps: Vec<String> = named
                .chain(tree.rust_inputs(&args[1]).iter().map(|p| tree.rel(p)))
                .collect();
            say(deps.join(" ") + "\n")
        }
        (guard, 1..) if !guard.starts_with('-') => say(tree.key_for(guard) + "\n"),
        _ => Reply {
            stdout: String::new(),
            stderr: "usage: karo-guard deps --all | --check | --keys <guard>... | --own <changed-paths file> <guard>... | --deps <guard> | <guard>\n"
                .to_owned(),
            code: 2,
        },
    }
}

mod check;
mod own;

#[cfg(test)]
mod tests;
