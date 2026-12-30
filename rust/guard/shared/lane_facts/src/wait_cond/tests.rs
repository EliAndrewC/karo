// Each form a condition takes, read and printed back, and what is none.

use super::{parse, refusal, Cond};

fn tasks(feature: &str, ids: &[&str]) -> Vec<String> {
    let _ = feature;
    ids.iter().map(|s| (*s).to_owned()).collect()
}

// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn each_form_parses_and_anything_else_is_no_condition() {
    let on = parse("on-develop:483 T38/T39").unwrap().unwrap();
    assert_eq!(
        on,
        Cond::OnDevelop {
            feature: "483".into(),
            tasks: tasks("483", &["T38", "T39"])
        }
    );
    assert_eq!(on.to_string(), "on-develop:483 T38,T39");
    let landed = parse(" landed:477 T397, T398 ").unwrap().unwrap();
    assert_eq!(landed.to_string(), "landed:477 T397,T398");
    let r = parse("ref:develop 1f4f7bdfe5").unwrap().unwrap();
    assert_eq!(
        r,
        Cond::Ref {
            name: "develop".into(),
            commit: "1f4f7bdfe5".into()
        }
    );
    assert_eq!(r.to_string(), "ref:develop 1f4f7bdfe5");
    assert_eq!(
        parse("batch:lane-423").unwrap().unwrap().to_string(),
        "batch:lane-423"
    );
    // the standalone list's own tasks, `S<n>`, are a feature's like any
    let own = format!("on-develop:{} S3,S3a", karo_text::names::STANDALONE);
    assert_eq!(parse(&own).unwrap().unwrap().to_string(), own);
    // a date, a trigger in words and an unknown word before a colon are no condition
    for plain in [
        "2026-12-12",
        "2026-12-12T14:30",
        "once 483 T38 lands",
        "note: later",
        "",
    ] {
        assert_eq!(parse(plain), None, "{plain}");
    }
    // a form's word with the form broken is refused, naming the forms
    for broken in [
        "on-develop:T38",
        "landed:483",
        "landed:483 38",
        "ref:develop",
        "ref:develop zz12345",
        "ref:a b c",
        "batch:",
        "batch:a b",
    ] {
        let e = parse(broken).unwrap().unwrap_err();
        let named = e.contains("is no condition") && e.contains("on-develop:<feature>");
        assert!(named, "{broken}: {e}");
    }
}

// Would catch a spelling of main that a wait gets through by, or a branch of another name refused.
// Asserts COORDINATOR_KEPT_AWAKE.nothing_waits_on_main.
#[test]
fn a_wait_on_main_is_known_and_has_its_form_on_develop() {
    for (text, develop) in [
        ("landed:483 T38,T39", Some("on-develop:483 T38,T39")),
        ("ref:origin/main 1f4f7bdfe5", Some("ref:develop 1f4f7bdfe5")),
        ("ref:main 1f4f7bdfe5", Some("ref:develop 1f4f7bdfe5")),
        (
            "ref:refs/remotes/origin/main~1 1f4f7bdfe5",
            Some("ref:develop 1f4f7bdfe5"),
        ),
        ("batch:lane-4", None),
    ] {
        let cond = parse(text).unwrap().unwrap();
        assert!(cond.on_main(), "{text}");
        let form = cond.on_develop().map(|c| c.to_string());
        assert_eq!(form.as_deref(), develop, "{text}");
    }
    for text in [
        "on-develop:483 T38",
        "ref:develop 1f4f7bdfe5",
        "ref:main-old 1f4f7bdfe5",
    ] {
        let cond = parse(text).unwrap().unwrap();
        assert!(!cond.on_main(), "{text}");
    }
    let on = parse("on-develop:483 T38").unwrap().unwrap();
    assert_eq!(on.on_develop(), Some(on));
    let said = refusal("make owe: x", "on-develop:483 T38");
    let (form, past) = (
        said.find("on-develop:").unwrap(),
        said.find("MAIN_OK=").unwrap(),
    );
    assert!(form < past, "{said}");
}
