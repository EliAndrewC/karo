// `make builders-start ACCOUNT=`.

use karo_lane::tiers::{set, BUILDER_ACCOUNT};

use super::{moves_named, Clone, BY, DISPATCHED};
use crate::dispatch::account::{FIELD, FILE};

// Catches a start on the setting's account where another is named, and one whose resume would lose it.
// Asserts BUILDER_ACCOUNT_BY_KNOB.named_start_own_account.
// Asserts POOL_TREES_KEPT_BUSY.named_started_together.
// Asserts BUILDER_SCHEDULING_POLICY.departure_refused.
#[test]
fn the_account_named_is_the_start_s_whatever_the_setting_says() {
    let c = Clone::new("s2203-account");
    set(c.dir.path(), BUILDER_ACCOUNT, "julie", BY).unwrap();
    let keys = c.dir.path().join(FILE);
    std::fs::create_dir_all(keys.parent().unwrap()).unwrap();
    std::fs::write(
        &keys,
        "KARO_KEY_ELI=k\nKARO_WORKSPACE_ELI=w\nKARO_BUDGET_ELI=200\n",
    )
    .unwrap();
    let r = c.ask(&[("TASKS", "standalone S1"), ("ACCOUNT", "eli")]);
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    assert_eq!(moves_named(&c.common, DISPATCHED)[0][FIELD], "eli");
    let launched = karo_lane_facts::launched::path(&c.common);
    let launched = std::fs::read_to_string(launched).unwrap();
    assert!(launched.contains("\"account\":\"eli\""), "{launched}");
    // with none named the setting stands: its key is not in the file, and the next is taken
    let r = c.ask(&[("TASKS", "standalone S2")]);
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    let second = &moves_named(&c.common, DISPATCHED)[1];
    assert!(second[FIELD].is_null());
    let why = second["passed"].as_str().unwrap();
    assert!(why.starts_with("julie's key has no "), "{why}");
}

// Catches a research task briefed on a key: the refusal comes before its brief, and is said.
// Asserts BUILDER_ACCOUNT_BY_KNOB.research_on_login.
#[test]
fn a_research_task_is_not_briefed_on_a_key() {
    let c = Clone::new("s1112-research");
    let root = c.dir.path();
    let keys = root.join(FILE);
    std::fs::create_dir_all(keys.parent().unwrap()).unwrap();
    std::fs::write(
        &keys,
        "KARO_KEY_ELI=k\nKARO_WORKSPACE_ELI=w\nKARO_BUDGET_ELI=200\n",
    )
    .unwrap();
    let home = root.join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&home).unwrap();
    let task = "---\nid: S2\ntitle: the work\nkind: local/map\nresearch: sources\n---\n\nwords\n";
    std::fs::write(home.join("S2.md"), task).unwrap();
    let r = c.ask(&[("TASKS", "standalone S2"), ("ACCOUNT", "eli")]);
    let said = "standalone S2: not started - refused: standalone S2 is research";
    assert!(r.stdout.starts_with(said), "{}", r.stdout);
    assert_eq!(c.asked(), "");
}
