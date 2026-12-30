use super::{cut, part, PART};

// A list of `n` questions, each some 1,000 characters.
fn list(name: &str, n: usize) -> String {
    let mut out = format!("### S7 Questions: {name}\n\n");
    for q in 1..=n {
        out += &format!("{q}. **Why?**\n   - {}\n", "é".repeat(980));
    }
    out
}

// Would catch: a print past the harness's limit given whole, a question cut in two or lost between parts, a part that does not say whose
// questions it opens with, and a short print dressed as a part.
// Asserts BUILDER_CONTEXT_CAP.call_reads_barred.
#[test]
fn a_long_print_comes_in_parts_that_hold_every_question_once() {
    let short = list("Aim", 4);
    assert_eq!(part(&short, 1), Ok(short.clone()));
    assert_eq!(part("", 1), Ok(String::new()));
    let long = format!(
        "{}{}{}",
        list("Aim", 4),
        list("Lane", 18),
        list("Change", 40)
    );
    let parts = cut(&long, PART);
    assert_eq!(parts.iter().map(|p| p.1).collect::<String>(), long);
    for (_, body) in &parts {
        assert!(body.chars().count() <= PART);
        assert!(body.starts_with("### ") || body.as_bytes()[0].is_ascii_digit());
    }
    let said: Vec<String> = (1..=3).map(|n| part(&long, n).unwrap()).collect();
    assert_eq!(parts.len(), 3);
    assert!(said[0].starts_with("==> part 1 of 3; the next: the same command with LISTS=2, in a call of its own\n### S7 Questions: Aim\n"));
    // the second opens at a list, the third inside one
    assert!(said[1].contains("LISTS=3, in a call of its own\n### S7 Questions: Change\n"));
    assert!(said[2].starts_with("==> part 3 of 3\n(goes on) ### S7 Questions: Change\n"));
    assert!(said.iter().all(|s| s.chars().count() < 30_000));
}

// Would catch: a number past the last part, or 0, answered with nothing.
// Asserts BUILDER_CONTEXT_CAP.call_reads_barred.
#[test]
fn a_part_there_is_not_is_refused_with_how_many_there_are() {
    for n in [0, 2] {
        let why = part("one line\n", n).unwrap_err();
        assert!(why.contains(&format!("LISTS={n} is no part of this print, which has 1")));
    }
}

// Would catch: a text with no question to break at cut inside a line or a character, or never cut at all.
// Asserts BUILDER_CONTEXT_CAP.call_reads_barred.
#[test]
fn with_no_question_a_part_ends_at_a_line_or_where_the_room_ends() {
    let bodies = |text| -> Vec<&str> { cut(text, 4).into_iter().map(|p| p.1).collect() };
    assert_eq!(bodies("éé\néé\n"), ["éé\n", "éé\n"]);
    assert_eq!(bodies("éééééé"), ["éééé", "éé"]);
    assert_eq!(bodies("\néééééé"), ["\n", "éééé", "éé"]);
}
