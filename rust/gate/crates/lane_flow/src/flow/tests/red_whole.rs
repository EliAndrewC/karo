// A RED PROMOTION FIXED WHOLE BY ONE BUILDER, through the flow: T01's hand-in is red, and one repair is filed with nothing searched or
// ejected. Its tree is `staging` as it stands when the builder starts, a commit nobody tested among it. The builder takes out a commit that
// is wrong, mends the red, and `make promotion-fix` puts the tree onto `develop` with no second promotion. What was handed in meanwhile
// conflicts on the way back into `staging`; the builder resolves it there, and the next promotion takes it.

use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_core::Reply;

use super::order::staged;
use super::repair::{held_as, MENDED};
use super::{handed, World, DEVELOP, STAGING, WORK};

// Promotion's checks for the builder's run: the tests are red without the mend and answer as a project's test command does with it; the rest pass.
const MAKEFILE: &str =
    "Makefile: ;\n%:\n\t@echo ran $@\nrust-changed:\n\t@test -e notes/mended.txt && printf 'answer: test passed\\trust/x\\nanswer: test done 1\\n'\n";
const WRONG: &str = "notes/wrong.txt";

fn fixed(w: &World) -> Reply {
    let env = |k: &str| (k == "MSG").then(|| "the notes mended, 901 taken out".to_owned());
    let words = ["promotion-fix".to_owned()];
    crate::lane::cli(&words, &w.tree, Path::new("/no/such/karo-gate"), &env)
}

fn holds(w: &World, branch: &str, file: &str) -> bool {
    let files = git(&w.root, &["ls-tree", "-r", "--name-only", branch]);
    files.lines().any(|f| f == file)
}

// Would catch a red searched or ejected, work that lands beside the fix taken into it or lost, and a fixed tree promoted a second time.
// Asserts RED_BATCH_SEARCH.red_promotion_given_whole, RUST_BUILD_SETTINGS.unchanged_from_cache.
#[test]
fn a_red_promotion_is_mended_whole_put_onto_develop_and_taken_back_into_staging() {
    let w = World::new("flow-red-whole");
    karo_os::testkit::knobs::write(&w.coordinator, "{}");
    let base = staged(&w, &[("Makefile", MAKEFILE)], "900: the checks");
    git(&w.root, &["update-ref", DEVELOP, &base]);
    handed(&w.hand_in());
    let red = |tree: &Path, _: &str| i32::from(!tree.join(MENDED).exists());
    assert!(w.promote_by(&red));
    assert_eq!(w.tip(DEVELOP), base);
    let open = karo_queue::builder_queue::repairs::open(&w.common);
    assert!(open.len() == 1 && open[0].promotion());
    // one more lands before the builder's tree is made, and one after
    let wrong = staged(&w, &[(WRONG, "x\n")], "901: a wrong one");
    held_as(&w, ("main", &open[0].id), Some(&open[0].id));
    assert_eq!(git(&w.tree, &["rev-parse", "HEAD"]), wrong);
    staged(&w, &[(WORK, "a later line\n")], "902: a later one");
    assert!(!w.promote_by(&red), "a snapshot beside the repair");
    // red still: nothing moves
    let said = fixed(&w);
    assert_eq!(said.code, 1, "{}{}", said.stdout, said.stderr);
    assert_eq!(w.tip(DEVELOP), base);
    git(&w.tree, &["revert", "-n", &wrong]);
    put(&w.tree, MENDED, "mended\n");
    put(&w.tree, WORK, "the fix's line\n");
    let said = fixed(&w);
    assert_eq!(said.code, 4, "{}{}", said.stdout, said.stderr);
    assert!(holds(&w, DEVELOP, WORK) && holds(&w, DEVELOP, MENDED));
    assert!(
        !holds(&w, DEVELOP, WRONG),
        "the wrong commit reached develop"
    );
    assert!(
        !w.promote_by(&red),
        "a snapshot before staging holds develop"
    );
    put(&w.tree, WORK, "both lines\n");
    git(&w.tree, &["add", "--", WORK]);
    let said = fixed(&w);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    git(&w.root, &["merge-base", "--is-ancestor", DEVELOP, STAGING]);
    assert!(karo_queue::builder_queue::repairs::open(&w.common).is_empty());
    assert!(!holds(&w, STAGING, WRONG));
    // the next promotion takes what landed beside the fix, its conflict's resolution with it
    assert!(w.promote_by(&red));
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
    let text = git(&w.root, &["show", &format!("{DEVELOP}:{WORK}")]);
    assert_eq!(text, "both lines");
    let all = crate::log::read(&w.common);
    let of = |event: &str| all.iter().filter(|l| l["event"] == event).count();
    assert_eq!((of("snapshot"), of("moved")), (2, 2));
    // fails with: promotion's own tree never brought, so that the cache was not filled before the repair's move (S3765)
    let fix = all
        .iter()
        .find(|l| l["event"] == "run" && l["repair"].is_string());
    let checks = fix.unwrap()["checks"].as_array().unwrap();
    let fill = checks.iter().find(|c| c["target"] == "rust-fill").unwrap();
    assert_eq!(fill["code"], 0, "{fill}");
    assert_eq!(of("eject") + of("attribute") + of("probe"), 0);
    assert!(all.iter().all(|l| l["prefix"].is_null()));
}
