// What a transcript of the days of the marks is read by, and the verdict on a wake.

use super::{marked, verdict, verdict_within, VERDICT_CUT};

// Would catch a message that was shown under a bold mark counted as held, or a held one with the word inside a sentence as shown.
#[test]
fn a_mark_is_read_where_it_opens_the_message() {
    for (text, shown) in [
        ("CHANGED: it is in.", true),
        ("\n**FAULT:** the lane stopped", true),
        ("QUESTION: Q7", true),
        ("The save CHANGED: no", false),
        ("Changed: a", false),
        ("", false),
    ] {
        assert_eq!(marked(text), shown, "{text}");
    }
}

// Would catch a verdict longer than its line, or one read inside a sentence.
// Asserts GM_ESCALATIONS_FILTERED.wake_said.
#[test]
fn a_verdict_is_one_short_line() {
    let long = format!("NEEDED: {}\nmore", "x".repeat(200));
    assert_eq!(verdict(&long).map(|v| v.len()), Some(VERDICT_CUT));
    assert_eq!(
        verdict("NEEDED: read it.\nmore").as_deref(),
        Some("NEEDED: read it.")
    );
    for none in ["", "It was NEEDED: yes", "Needed: yes"] {
        assert_eq!(verdict(none), None, "{none}");
    }
}

// Would catch a verdict under a marked message left uncounted, one read inside a sentence, and the later of two taken.
// Asserts GM_ESCALATIONS_FILTERED.wake_said.
#[test]
fn a_verdict_is_found_on_whichever_line_it_stands() {
    let closes = "CHANGED: the map is up.\n\n**NOT NEEDED:** a job does it.\nNEEDED: no";
    assert_eq!(verdict(closes), None);
    assert_eq!(
        verdict_within(closes).as_deref(),
        Some("NOT NEEDED: a job does it.")
    );
    assert_eq!(verdict_within("CHANGED: up.\nIt was NEEDED: yes"), None);
}

// Would catch a line for the GM lost beside another, or said twice.
// Asserts TARGET_TIME_RATCHETED.past_figure_worked.
#[test]
fn what_waits_for_the_gm_is_told_whole_and_once() {
    let d = karo_os::tempdir::TempDir::new("shown-next");
    std::fs::create_dir_all(karo_text::names::lane_dir(&d)).unwrap();
    assert_eq!(super::told_next(&d), None);
    super::to_tell(&d, "- one");
    super::to_tell(&d, "- two");
    assert!(super::told_next(&d).unwrap().ends_with(":\n- one\n- two"));
    assert_eq!(super::told_next(&d), None);
}

// Catches a day's figure lost before the GM's prompt, or said twice.
// Asserts GM_ESCALATIONS_FILTERED.wake_said.
#[test]
fn a_day_s_figure_is_said_once() {
    let d = karo_os::tempdir::TempDir::new("shown-day");
    std::fs::create_dir_all(karo_text::names::lane_dir(&d)).unwrap();
    assert_eq!(super::day_said(&d), None);
    super::day_ended(&d, "9 turns\n");
    assert_eq!(super::day_said(&d).as_deref(), Some("9 turns"));
    assert_eq!(super::day_said(&d), None);
}

// Would catch a wake that speaks of a message counted as one that is about none.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_wake_about_no_message_is_known_by_its_opening() {
    let told = super::about_no_message(" watchdog: a tree stands");
    assert_eq!(told, Some("watchdog:"));
    assert_eq!(super::about_no_message("a hook spoke"), None);
    let spoken = format!("watchdog: x\n{}", super::OF_A_MESSAGE[0]);
    assert_eq!(super::about_no_message(&spoken), None);
}
