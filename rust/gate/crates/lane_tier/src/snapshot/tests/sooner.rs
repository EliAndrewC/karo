// The red crates a prefix changed asked before its whole checks (`red/bisect/sooner.rs`), over the tier's whole step.

use serde_json::json;

use super::part::{crates_red, stepped_by, RedCrate};
use super::*;

const A: &str = "rust-test CRATE=rust/crate_a";
const B: &str = "rust-test CRATE=rust/crate_b";
const SAID_A: &str = "thread 'a' panicked at crate_a/lib.rs:1:1:\n";
const SAID_B: &str = "thread 'b' panicked at crate_b/lib.rs:1:1:\n";
const SAID_C: &str = "thread 'c' panicked at crate_c/lib.rs:1:1:\n";
const BAD: &str = "rust/crate_a/bad.rs";

// A world whose `develop` holds `crate_a`, `crate_b` built on it, and `crate_c` on neither.
fn world(tag: &str) -> World {
    let w = World::new(tag);
    let manifest = |name: &str, rest: &str| {
        let text = format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n{rest}");
        commit(&w.root, &format!("rust/{name}/Cargo.toml"), &text);
    };
    manifest("crate_a", "");
    manifest(
        "crate_b",
        "[dependencies]\ncrate_a = { path = \"../crate_a\" }\n",
    );
    manifest("crate_c", "");
    for r in [STAGING, DEVELOP, MAIN] {
        git(&w.root, &["update-ref", r, "HEAD"]);
    }
    w
}

// One step over `checks`: a run of a crate is red in what `reds` says of its tree for that crate, the whole `rust-changed` in all of it, and a
// run of hook suites where the tree holds `BAD` and `suite` is set.
fn stepped(w: &World, checks: &[&str], reds: &dyn Fn(&Path) -> Vec<RedCrate>, suite: bool) {
    let make = |tree: &Path, target: &str, attempt: &Path| {
        if target.starts_with("hooks-") {
            let red = suite && tree.join(BAD).exists();
            let said = "HOOK TESTS FAILED: karo-gate.sh (whole log kept: /x)\n  FAIL  case 1\n";
            let had = std::fs::read_to_string(attempt).unwrap_or_default();
            std::fs::write(attempt, had + if red { said } else { "" }).unwrap();
            return i32::from(red);
        }
        let mut red = reds(tree);
        if let Some(own) = target
            .split_whitespace()
            .find_map(|t| t.strip_prefix("CRATE="))
        {
            red.retain(|(krate, ..)| *krate == own);
        }
        crates_red(w, tree, (target, attempt), &red)
    };
    stepped_by(w, checks, &make);
}

// Each prefix's length and the targets it was asked.
fn asked(w: &World) -> Vec<(u64, Vec<String>)> {
    let of = |r: &Value| {
        let targets = r["checks"].as_array().unwrap().iter();
        let targets = targets.map(|c| c["target"].as_str().unwrap().to_owned());
        (r["k"].as_u64().unwrap(), targets.collect())
    };
    prefix_runs(w, "check-1").iter().map(of).collect()
}

fn ejected(w: &World) -> Vec<Value> {
    let all = of(w, "eject");
    all.iter().map(|l| l["change"].clone()).collect()
}

// CHECK-4462's prefix 8 showed its red after 17.8 minutes, at the end of every crate's build. A prefix that changed the red crate is asked that
// crate first, and nothing more where it is red; where it is green the whole goes on, and `develop` moves by the whole alone. A prefix that
// did not change it is asked the whole at once. Catches a whole run on a prefix known red, a green taken from one crate, and work added to
// the prefixes that hold nothing of the red.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_prefix_is_asked_the_red_crate_it_changed_before_the_whole() {
    let w = world("check-sooner");
    let mut chain = Vec::new();
    for f in ["f0.txt", "f1.txt", "rust/crate_a/l.rs", BAD, "f4.txt"] {
        chain.push(w.hand_in(f));
    }
    chain.push(w.hand_in("f5.txt"));
    let red = [("rust/crate_a", "test", SAID_A)];
    let reds = |tree: &Path| red[..usize::from(tree.join(BAD).exists())].to_vec();
    stepped(&w, &["rust-changed"], &reds, false);
    assert_eq!(ejected(&w), [json!(chain[3])]);
    let asked = asked(&w);
    assert!(asked.len() > 1, "{asked:?}");
    for (k, targets) in &asked {
        let want: &[&str] = match k {
            1 | 2 => &["rust-changed"],
            3 => &[A, "rust-changed"],
            _ => &[A],
        };
        assert_eq!(targets, want, "{k}");
    }
    assert!(asked.iter().any(|(k, _)| *k == 3) && asked.iter().any(|(k, _)| *k > 3));
}

// The bad change turns red its own crate, the one built on it and a suite; a later one turns `crate_c` red. The prefix is asked the first
// alone, then the other two, not `crate_c`, which rests on nothing it changed. Both changes are put out, the first once. Catches a crate
// or a suite left unasked, for which the same change would be searched for again.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_prefix_red_in_its_own_crate_is_asked_the_others_that_rest_on_its_changes() {
    let w = world("check-sooner-others");
    let mut chain = Vec::new();
    for f in ["f0.txt", BAD, "f2.txt", "rust/crate_c/bad.rs"] {
        chain.push(w.hand_in(f));
    }
    let reds = |tree: &Path| {
        let mut red = Vec::new();
        if tree.join(BAD).exists() {
            red.push(("rust/crate_a", "test", SAID_A));
            red.push(("rust/crate_b", "test", SAID_B));
        }
        if tree.join("rust/crate_c/bad.rs").exists() {
            red.push(("rust/crate_c", "test", SAID_C));
        }
        red
    };
    stepped(&w, &["rust-changed", "hooks-changed"], &reds, true);
    assert_eq!(ejected(&w), [json!(chain[1]), json!(chain[3])]);
    let suite = "hooks-test HOOKS_OWN=HEAD HOOKS_NAMED=karo-gate.sh";
    let asked = asked(&w);
    let of_two = asked.iter().find(|(k, _)| *k == 2).unwrap();
    assert_eq!(of_two.1, [A, B, suite]);
}
