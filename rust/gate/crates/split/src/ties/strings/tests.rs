use super::{Code, TOKEN_IS};

// Catches the pattern run by the library's slow engine again, and a word that ends in `r` or `b` cut there for the string after it.
#[test]
fn a_token_is_read_by_one_engine_and_no_word_is_cut_for_a_string() {
    assert!(karo_text::regex::whole(TOKEN_IS));
    let code = Code::of(r##"for"\"" ab"c" b"d" br"\" r#"e"f"#"##);
    let texts: Vec<&str> = code.tokens.iter().map(|t| t.text).collect();
    let wanted = [
        "for",
        r#""\"""#,
        "ab",
        r#""c""#,
        r#"b"d""#,
        r#"br"\""#,
        r##"r#"e"f"#"##,
    ];
    assert_eq!(texts, wanted);
}

// Catches a line told wrong, by which a name left would be given another's reason, and a string over many lines missed on its last.
#[test]
fn a_token_is_found_on_each_line_it_stands_on() {
    let code = Code::of("a\n\"b\nc\" d\n\n// e\nf }");
    let on = |line| code.on(line).map(|(_, t)| t.text).collect::<Vec<_>>();
    let long = "\"b\nc\"";
    assert_eq!(on(1), ["a"]);
    assert_eq!((on(2), on(3)), (vec![long], vec![long, "d"]));
    assert_eq!((on(4), on(5), on(6)), (vec![], vec![], vec!["f", "}"]));
}

// Catches what follows a test taken for a test, and an item that a test's mark does not reach.
#[test]
fn a_tests_mark_covers_the_item_after_it() {
    for (text, tests) in [
        (
            "#[cfg(test)] use a::{b, c}; d",
            "# [ cfg ( test ) ] use a :: { b , c } ;",
        ),
        (
            "#[cfg(any(test, x))] #[y] fn b(z: [u8; 2]) {} c",
            "# [ cfg ( any ( test , x ) ) ] # [ y ] fn b ( z : [ u8 ; 2 ] ) { }",
        ),
        ("#[cfg(not(test))] fn b() {}", ""),
        ("#[cfg(test)] fn", "# [ cfg ( test ) ] fn"),
    ] {
        let code = Code::of(text);
        let marked = code.tokens.iter().filter(|t| t.test);
        assert_eq!(marked.map(|t| t.text).collect::<Vec<_>>().join(" "), tests);
    }
}

// Catches a string in a pattern or a search taken for one only said, and one only said taken for one looked for.
#[test]
fn a_string_is_looked_for_where_it_is_matched_or_searched() {
    let looked = |text: &str| {
        let code = Code::of(text);
        let mut strings = (0..code.tokens.len()).filter(|at| code.said(*at).starts_with('"'));
        let first = strings.next().unwrap();
        code.looked_for(first)
    };
    for (text, wanted) in [
        (r#"matches!(x, "a")"#, true),
        (r#"json!({"k": 1})"#, false),
        (r#"assert!(x, "a")"#, false),
        (r#"println!("a")"#, false),
        (r#"match x { m::n::Some("a") => 1 }"#, true),
        (r#"f(b | "a")"#, false),
        (r#"f(Some(1) | "a")"#, true),
        (r#"["a"].contains(x)"#, true),
        (r#"["a"].join(x)"#, false),
        (r#"[["a"]]"#, false),
        (r#"#![x = "a"]"#, false),
    ] {
        assert_eq!(looked(text), wanted, "{text}");
    }
}
