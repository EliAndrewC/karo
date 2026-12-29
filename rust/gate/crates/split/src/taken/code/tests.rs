use super::Code;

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
