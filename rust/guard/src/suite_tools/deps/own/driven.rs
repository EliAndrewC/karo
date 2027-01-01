// PROCESS: HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier
// PROCESS: CHECK_RUN_AT_LATEST_STAGE.correctness_at_promotion
// The compiled code of OTHER hooks that a suite starts (S3317). A suite was chosen by its own guard's module alone, so one that starts many
// stood unrun while they changed: 532 T49 changed escalation-hooks' Rust in check-5100 and broke a case of `test-guard-log.sh`, which
// ran next in check-5107, for another's change. So did a shell gate's suite, whose decisions are the gate binary's.
//
// - guards: a suite that starts a file of its own directory by a computed name (`"$HERE/$g.sh"`) starts each guard its code names. One
//   that names guards and starts none so has them as words of a fixture, or as a link, which is in its key;
// - the gate's crates: a script hands `karo-gate.sh` a word (`plan push`), and the code behind it is the crate or module of that name
//   under `rust/gate/`, or a crate that begins with it (`land_carry` for `land`), its tests left out. The script is the guard's own, or any
//   of `scripts/` for the suite held to them all; a suite that calls this tree's launcher itself hands it words too. A word whose code
//   has another name (`own-make`, in `lock`) is looked up in the programs' tables of words, and not seen where its arm there calls no module.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{module_entries, readers, tree_root};
use crate::suite_tools::deps::{every_file, found, re, Tree, HELD_WHOLE_TREE};

const GATE: &str = "rust/gate/";

// What a script calls the launcher by: its path, a function that calls it (`gate() { gate_ask "$X/karo-gate.sh" "$@"; }`), or a variable
// set to it (`LT_GATE="$X/karo-gate.sh"`).
const BY_PATH: &str = r"/karo-gate\.sh";
static WRAPPER: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^\s*(?P<name>\w+)\(\) *\{.*/karo-gate\.sh"));
// The path of this tree's launcher in a suite's own text: a fixture's is another.
const BY_ROOT: &str = r"(?:/\.\./\.\.|\$\{?ROOT\}?)/scripts/gates/karo-gate\.sh";
// An arm of a gate program's table: `"own-make" => |a| lock::own_make_cli(a)`.
static ARM: LazyLock<Regex> = LazyLock::new(|| {
    re(r#""(?P<word>[a-z-]+)" => (?:\|\w+\| )?(?:\{\s*)?(?:karo_gate_)?(?P<module>[a-z_]+)::"#)
});
static HOOK: LazyLock<Regex> = LazyLock::new(|| re(r"(?P<name>[a-z][a-z-]*-hooks)\b"));

fn all(pattern: &Regex, group: &str, text: &str) -> Vec<String> {
    let mut out: Vec<String> = pattern
        .captures_iter(text)
        .map_while(Result::ok)
        .map(|c| c[group].to_owned())
        .collect();
    out.sort();
    out.dedup();
    out
}

// The words that `text` hands the launcher, which it calls by `caller`, a pattern.
fn words(text: &str, caller: &str) -> Vec<String> {
    let after = format!(r#"(?:{caller})"? +"?(?P<word>[a-z][a-z-]*)"#);
    all(&re(&after), "word", text)
}

// The other guards in Rust that `guard`'s suite starts.
pub(super) fn guards(tree: &Tree, guard: &str) -> Vec<String> {
    let codes: Vec<_> = tree
        .suite_files(guard)
        .iter()
        .map(|n| tree.code(n))
        .filter(|c| found(&tree_root::COMPUTED_NAME, c))
        .collect();
    all(&HOOK, "name", &codes.join("\n"))
        .into_iter()
        .map(|g| format!("{g}.sh"))
        .filter(|g| g != guard && !module_entries(&tree.root, g).is_empty())
        .collect()
}

// Whether `changed` holds a file of the gate's code behind a word that `guard`'s script hands the launcher.
pub(super) fn gate_moved(tree: &Tree, guard: &str, changed: &[String]) -> bool {
    let moved: Vec<Vec<&str>> = changed
        .iter()
        .filter_map(|p| p.strip_prefix(GATE))
        .filter(|p| Path::new(p).extension().is_some_and(|e| e == "rs"))
        .map(|p| p.split('/').collect::<Vec<_>>())
        .filter(|parts| !readers::is_test(parts))
        .collect();
    if moved.is_empty() {
        return false;
    }
    // the scripts asked for: the guard's own, or every one for the suite held to them all
    let scripts = tree.index.iter().filter(|(n, p)| {
        let own = n == guard || (guard == HELD_WHOLE_TREE && n.ends_with(".sh"));
        own && p.starts_with(&tree.scripts)
    });
    let scripts: Vec<_> = scripts.map(|(n, _)| tree.code(n)).collect();
    let suite: Vec<_> = tree
        .suite_files(guard)
        .iter()
        .map(|n| tree.code(n))
        .collect();
    let mut words = words(&suite.join("\n"), BY_ROOT);
    for code in scripts {
        let mut callers = vec![BY_PATH.to_owned()];
        callers.extend(
            all(&WRAPPER, "name", &code)
                .iter()
                .map(|f| format!(r"\b{f}")),
        );
        callers.extend(tree_root::uses(&tree_root::GATE_SET, &code));
        words.extend(self::words(&code, &callers.join("|")));
    }
    let programs = every_file(&tree.root.join("rust/gate/programs"));
    let tables = programs.iter().filter(|p| p.ends_with("src/lib.rs"));
    for text in tables.map(|p| std::fs::read_to_string(p).unwrap_or_default()) {
        let arms = ARM.captures_iter(&text).map_while(Result::ok);
        let asked = arms.filter(|c| words.iter().any(|w| *w == c["word"]));
        let modules: Vec<String> = asked.map(|c| c["module"].to_owned()).collect();
        words.extend(modules);
    }
    words.iter().any(|word| {
        let name = word.replace('-', "_");
        let crates = format!("{name}_");
        moved.iter().any(|parts| {
            parts
                .iter()
                .any(|p| p.strip_suffix(".rs").unwrap_or(p) == name)
                || (parts[0] == "crates" && parts[1].starts_with(&crates))
        })
    })
}
