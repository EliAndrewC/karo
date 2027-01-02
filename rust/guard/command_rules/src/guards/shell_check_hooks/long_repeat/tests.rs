// `long-repeat`: which greps are refused, and the command printed in their place.

use super::long_repeat;

// The command a refusal of `cmd` prints in its place.
fn printed(cmd: &str) -> String {
    let said = long_repeat(cmd).unwrap_or_else(|| panic!("passed: {cmd}"));
    let line = said.lines().find_map(|l| l.strip_prefix("    "));
    line.unwrap_or("none").to_owned()
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.long_repeat.
// Would catch one of the greps that filled the memory let through, by `xargs`, in a pipe, by a bundled option or in a `$(...)`, and a
// command printed that is another search.
#[test]
fn a_grep_with_a_long_count_is_refused_with_the_same_command_under_p() {
    for (cmd, run) in [
        (
            r"grep -E '^.{0,4000}Exit code (124|143|137)' a.jsonl",
            r"grep -P '^.{0,4000}Exit code (124|143|137)' a.jsonl",
        ),
        (
            r"cd /x; cat a | grep -ohE '.{201}x\>' | head",
            r"grep -ohP '.{201}x\b'",
        ),
        (
            r"find . -print0 | LC_ALL=C xargs -0 -n 50 grep -haE '.{0,3000}a'",
            r"LC_ALL=C xargs -0 -n 50 grep -haP '.{0,3000}a'",
        ),
        ("egrep -o 'a{300,}' f", "grep -P -o 'a{300,}' f"),
        ("n=$(grep -cE 'a{,300}' f)", "grep -cP 'a{,300}' f"),
        (
            "grep --extended-regexp -e 'a{300}' f",
            "grep -P -e 'a{300}' f",
        ),
        // the machine's grep takes one pattern under -P
        ("grep -E -e 'b' -e 'a{300}' f", "none"),
        (
            r"find . -name '*.md' -exec grep -hE 'a{300}' {} +",
            r"find . -name '*.md' -exec grep -hP 'a{300}' {} +",
        ),
        // a basic pattern, whose bare brackets are letters
        (
            r#"grep -o '(.\{0,2600\}[^"\]\(a\|b\)\+?\.' f"#,
            r#"grep -P -o '\(.{0,2600}[^"\\](a|b)+\?\.' f"#,
        ),
        (r"grep -G 'a\{300\}' f", r"grep -P 'a{300}' f"),
        (
            r"/usr/bin/grep -E '[]a[:alpha:]\n[:x]{300}\\' f",
            r"/usr/bin/grep -P '[]a[:alpha:]\n[:x]{300}\\' f",
        ),
        // no pattern to print it with: it is not written as grep is given it
        (r#"grep -E "a\"{300}" f"#, "none"),
        ("grep -E 'a{300}' $(ls | tail -1)/f", "none"),
    ] {
        assert_eq!(printed(cmd), run, "{cmd}");
    }
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.long_repeat.
// Would catch a search that holds little refused, and one only written about.
#[test]
fn a_short_count_another_engine_and_a_text_pass() {
    for cmd in [
        "grep -oE '.{0,200}x.{0,200}' f",
        r"grep -o '.\{200\}x' f",
        "grep -oP '.{0,2600}x' f",
        "grep -F 'a{300}' f",
        "rg -o '.{0,2600}x' f",
        // letters there, and no count
        "grep 'a{300}' f",
        r"grep -E 'a\{300\}' f",
        "grep -f 'a{300}' f",
        "echo \"grep -E 'a{300}' f\"",
        "cat > n.md <<'X'\ngrep -E 'a{300}' f\nX",
        "echo {300}; grep",
    ] {
        assert_eq!(long_repeat(cmd), None, "{cmd}");
    }
}
