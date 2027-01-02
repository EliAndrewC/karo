// What counts as a key out of credit, and the builder on it started again: its session, its tree and the next account.

use std::path::Path;

use crate::dispatch::account::marks;
use crate::dispatch::run::restart::At;
use crate::dispatch::{alone, stand};

use super::described::{env, keys, launched, launches, refused, transcript, SESSION};
use super::{found, money};

const NOW: &str = "2027-01-01T12:00:00Z";

// Catches a plain rate limit or bad request that marks a key spent for the month, or a want of credit in any documented words that does not.
// Asserts BUILDER_ACCOUNT_BY_KNOB.refused_key_resumed.
#[test]
fn want_of_credit_is_told_from_any_other_error() {
    for (error, text) in [
        ("billing_error", "There's an issue with your billing"),
        (
            "invalid_request",
            "Credit balance is too low · Add funds: clau.de/add-funds",
        ),
        ("", "Credit balance too low · Add funds"),
        (
            "invalid_request",
            "You have reached your specified API usage limits.",
        ),
        (
            "",
            "You have reached your specified workspace API usage limits",
        ),
        (
            "rate_limit",
            "{\"error_code\":\"enforced_spend_limit_reached\"}",
        ),
    ] {
        assert!(money(error, text), "{error}: {text}");
    }
    for (error, text) in [
        ("rate_limit", "You've hit your weekly limit · resets Dec 30"),
        ("rate_limit", "This request would exceed your rate limit"),
        (
            "invalid_request",
            "messages.1: text content blocks must be non-empty",
        ),
    ] {
        assert!(!money(error, text), "{error}: {text}");
    }
}

// Catches a builder whose key ran out started anew, its session lost, or started on the spent key; and a login that ends at once since it
// was not told that it may go on with a key's session (seen four times on 2027-01-02).
// Asserts BUILDER_ACCOUNT_BY_KNOB.refused_key_resumed.
#[test]
fn a_refused_builder_goes_on_with_its_session_on_the_next_account_to_the_login() {
    let (t, common) = stand::repo("refused-go");
    let (home, tree) = (t.path(), t.path().join("b3"));
    keys(home);
    let env = env(home);
    let at = At {
        common: &common,
        env: &env,
        now: NOW,
    };
    let mut out = launched(&common, home, (&tree, "run-x"));
    let mut names = Vec::new();
    // the login alone is told that it may go on with a key's session
    for flag in ["", " --allow-account-switch"] {
        refused(home, &tree, "billing_error", "Credit balance is too low");
        let (sent, on) = found(at, &out).unwrap().go(at, None).unwrap();
        out = sent.log.to_string_lossy().into_owned();
        let said = std::fs::read_to_string(&out).unwrap();
        let held = said.starts_with(&format!("-p --resume {SESSION}{flag}\n"));
        assert!(held, "{said}");
        let held_2 = said.contains(&format!("resumed this session on {}.", on.said()));
        assert!(held_2, "{said}");
        // one that ended with no turn of its own: the refusal before it is not its key's
        assert!(found(at, &out).is_none());
        names.push(on.name);
    }
    assert_eq!(names, ["julie", "inherit"]);
    let rows = launches(&common);
    assert_eq!(rows[1]["account"], "julie");
    assert!(rows[2].get("account").is_none() && rows[2]["session"] == SESSION);
    // on the login nothing is a key's, whatever it is refused for
    assert!(found(at, &out).is_none());
    assert!(found(at, "/no/such.log").is_none());
}

// Catches an end of any other kind, or the refusal of an earlier account, taken for this key's.
// Asserts BUILDER_ACCOUNT_BY_KNOB.refused_key_resumed.
#[test]
fn an_end_of_another_kind_marks_no_key() {
    let (t, common) = stand::repo("refused-not");
    let (home, tree) = (t.path(), t.path().join("b3"));
    keys(home);
    let env = env(home);
    let at = At {
        common: &common,
        env: &env,
        now: NOW,
    };
    let out = launched(&common, home, (&tree, "run-x"));
    refused(home, &tree, "rate_limit", "You've hit your weekly limit");
    assert!(found(at, &out).is_none());
    // the same words as its own message, and the error of before it was launched
    refused(home, &tree, "billing_error", "Credit balance is too low");
    let file = transcript(home, &tree);
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, text.replace("\"isApiErrorMessage\":true", "\"x\":1")).unwrap();
    assert!(found(at, &out).is_none());
    std::fs::write(&file, &text).unwrap();
    assert!(super::last_refused(&file, "2099-01-01T00:00:00Z").is_none());
    let now = karo_gate_core::record::repo::utc_now();
    assert_eq!(marks::standing(&common, "eli", &now, &str::is_empty), None);
}

// A builder with no transcript is read by its output, and given its first prompt again; one whose command is not on record is not started.
// Asserts BUILDER_ACCOUNT_BY_KNOB.refused_key_resumed.
#[test]
fn a_refused_builder_with_no_transcript_is_given_its_first_prompt_again() {
    let (t, common) = stand::repo("refused-printed");
    let (home, tree) = (t.path(), t.path().join("b3"));
    keys(home);
    let env = env(home);
    let at = At {
        common: &common,
        env: &env,
        now: NOW,
    };
    let out = launched(&common, home, (&tree, "run-x"));
    for own in ["STATE: the message is \"Credit balance is too low\"\n", ""] {
        std::fs::write(&out, own).unwrap();
        assert!(found(at, &out).is_none());
    }
    std::fs::write(&out, "API Error: 400 Credit balance is too low\n").unwrap();
    let was = found(at, &out).unwrap();
    // named for eli at its start, whose key is spent: the next all the same
    let (sent, on) = was.go(at, Some("eli")).unwrap();
    assert_eq!(on.name, "julie");
    let said = std::fs::read_to_string(&sent.log).unwrap();
    assert_eq!(said, "-p\nthe first prompt\n");
    std::fs::remove_file(alone::cmd_of(Path::new(&out))).unwrap();
    let why = found(at, &out).unwrap().go(at, None).err().unwrap();
    assert_eq!(why, "its command is not on record");
}
