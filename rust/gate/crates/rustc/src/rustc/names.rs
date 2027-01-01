// Which function a symbol of the coverage report is, whatever types it was built for.

// PROCESS: COVERAGE_FLOOR_FULL.own_lines_own_tests
// The symbol's path with no crate hash and no generic arguments, so that every build of one generic function, its copy built for no
// type among them, has one name. A closure keeps its number, and a method the type it is on. A symbol that is no Rust one stays as it is.
pub(super) fn function_of(symbol: &str) -> String {
    let full = format!("{:#}", rustc_demangle::demangle(symbol));
    let mut out = String::new();
    // How many brackets are open inside a list of generic arguments, which is left out.
    let mut left_out = 0_u32;
    let mut last = ' ';
    for c in full.chars() {
        // The `>` of a function type's `->` closes nothing.
        let arrow = last == '-' && c == '>';
        if left_out > 0 {
            left_out = match c {
                '<' => left_out + 1,
                '>' if !arrow => left_out - 1,
                _ => left_out,
            };
        } else if c == '<' && (last == ':' || last == '_' || last.is_alphanumeric()) {
            left_out = 1;
        } else {
            out.push(c);
        }
        last = c;
    }
    out.replace("::::", "::").trim_end_matches("::").to_owned()
}
