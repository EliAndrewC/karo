use super::super::line::{peek, Line};

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch a field of a kind not thought of ending the reading of its whole line, and a long list held whole.
#[test]
fn a_line_keeps_its_short_fields_and_the_length_of_its_lists() {
    let many: Vec<String> = (0..20).map(|n| format!("\"w{n}\"")).collect();
    let text = format!(
        "{{\"t\":\"2026-03-01T00:00:00.500Z\",\"n\":-2,\"f\":1.5,\"yes\":true,\"no\":false,\"nil\":null,\"map\":{{\"a\":[1]}},\"mix\":[\"a\",{{}},3],\"many\":[{}]}}",
        many.join(",")
    );
    let v: Line = serde_json::from_str(&text).unwrap();
    assert_eq!(
        (v.number("n"), v.number("f"), v.number("t")),
        (Some(-2.0), Some(1.5), None)
    );
    assert_eq!(
        (
            v.length("mix"),
            v.words("mix").len(),
            v.length("many"),
            v.words("many").len()
        ),
        (Some(3), 1, Some(20), 8)
    );
    assert_eq!(
        (
            v.length("t"),
            v.words("t").len(),
            v.text("n"),
            v.has("nil"),
            v.has("gone")
        ),
        (None, 0, "", true, false)
    );
    assert_eq!(
        (v.said("yes"), v.said("no"), v.said("n"), v.said("gone")),
        (Some("true".to_owned()), None, Some("-2".to_owned()), None)
    );
    assert!(v.time("t").is_some_and(|t| (t.fract() - 0.5).abs() < 1e-6));
    assert!(serde_json::from_str::<Line>("[1]").is_err());
    assert_eq!(
        (peek(&text, "t"), peek(&text, "u")),
        (Some("2026-03-01T00:00:00.500Z"), None)
    );
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch the words of a refused kind of value lost.
#[test]
fn a_value_of_no_known_kind_is_named() {
    use serde::de::value::{BytesDeserializer, Error};
    use serde::Deserialize as _;
    let read = super::super::line::Field::deserialize(BytesDeserializer::<Error>::new(b"x"));
    assert!(read.unwrap_err().to_string().contains("a value"));
}

// Would catch a line read from bytes, as the logs are, losing what follows a field that holds an object.
// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
#[test]
fn a_line_of_bytes_passes_over_a_field_that_holds_an_object() {
    let v: Line = serde_json::from_slice(br#"{"map":{"a":{"b":1}},"n":2}"#).unwrap();
    assert_eq!(v.number("n"), Some(2.0));
    assert!(v.said("map").is_none() && v.items("map").is_empty());
}

// Would catch the crates of a large build cut to the eight that a list of words is cut to.
// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
#[test]
fn every_object_of_a_list_is_kept_by_its_texts() {
    let made = vec![r#"{"what":"rye","secs":1.5,"with":["a"]}"#; 20].join(",");
    let v: Line = serde_json::from_str(&format!("{{\"made\":[{made}]}}")).unwrap();
    let one = super::super::line::Item::from([("what".to_owned(), "rye".to_owned())]);
    assert_eq!(v.items("made"), vec![one; 20]);
    assert_eq!((v.length("made"), v.words("made").len()), (Some(20), 0));
}
