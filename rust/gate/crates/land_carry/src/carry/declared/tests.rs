// What two tasks each declared in one Rust source, by the cases that stopped their hand-ins.

use super::{items, merged, names};

// Catches two tasks that each took one more name from a module stopped at the second's hand-in; a name a side took out put back; and a
// name laid twice, or for two things, which does not compile.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
#[test]
fn imports_and_modules_take_what_both_sides_put_in_and_out() {
    // S3561's replay: S2292, S2592, T62 and S2276
    let base = "use super::{line, next, KIND};\n";
    assert_eq!(
        names(
            "use super::{line, next, KIND, PAST};\n",
            base,
            "use super::{clock, line, KIND};\n"
        ),
        Some("use super::{clock, line, KIND, PAST};\n".to_owned())
    );
    let base = "use super::super::{rounds, split, FOUND};\nuse super::{answers, last};\n";
    assert_eq!(
        names(
            &base.replace("split, ", ""),
            base,
            &base.replace("last", "standing")
        ),
        Some("use super::super::{rounds, FOUND};\nuse super::{answers, standing};\n".to_owned())
    );
    assert_eq!(
        names(
            "use super::{by_name, each};\n",
            "use super::each;\n",
            "use a::Listed;\n\nuse super::each;\n"
        ),
        Some("use a::Listed;\nuse super::{by_name, each};\n".to_owned())
    );
    assert_eq!(
        names(
            "mod a;\n",
            "mod a;\nmod b;\n",
            "mod b;\npub(crate) mod c;\n"
        ),
        Some("pub(crate) mod c;\n".to_owned())
    );
    // two groups stay apart, each name once, whatever its kind: a module and a function of its name are two
    assert_eq!(
        names(
            "mod b;\n\nuse a::{self, B};\n",
            "",
            "mod b;\nmod c;\nuse c::c;\nuse d::*;\n"
        ),
        Some("mod b;\nmod c;\n\nuse a::{self, B};\nuse c::c;\nuse d::*;\n".to_owned())
    );
    // a list too long for a line, as the format lays it
    let long = |n: usize| format!("name_of_some_length_{n}");
    let list = |to: usize| (0..to).map(long).collect::<Vec<_>>().join(", ");
    let wide = names(
        &format!("use a::{{{}}};\n", list(4)),
        "use a::z;\n",
        "use a::{z, BEFORE_ALL};\n",
    );
    let rest = format!("name_of_some_length_3,\n    BEFORE_ALL,\n}};\n");
    assert_eq!(wide, Some(format!("use a::{{\n    {}, {rest}", list(3))));
    let stops = [
        // one name from two places, one in two forms, and one list within a list that both changed
        ("use a::Said;\n", "", "use b::Said;\n"),
        ("use a::b;\n", "", "pub use a::b;\n"),
        (
            "use a::{b::{c, d}, x};\n",
            "use a::{b::c, x};\n",
            "use a::{b::{c, e}, x};\n",
        ),
        // what holds anything else: an attribute, a comment, code, an unclosed list
        ("#[cfg(test)]\nmod a;\n", "", "mod b;\n"),
        ("mod a;\n", "", "// what b is\nmod b;\n"),
        ("use a::b;\n", "use a::{\n", "use a::c;\n"),
        ("use a::b;\n", "", "reuse c;\n"),
        ("use a::{b}::c;\n", "", "use a::d;\n"),
        ("use a::r#b;\n", "", "use a::d;\n"),
    ];
    for (ours, base, theirs) in stops {
        assert_eq!(names(ours, base, theirs), None, "{ours}");
    }
}

// Catches two tasks' tests at the end of one file stopped, 17 hand-ins from 2026-12-27 to 2027-01-01; an item cut in two kept as whole;
// and one name from both sides, which does not compile.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
#[test]
fn whole_items_added_at_one_place_are_kept_from_both_sides() {
    let one = "\n// Catches a.\n#[test]\nfn a() {\n    let x = 1;\n}\n";
    let two = "\npub(crate) const fn b(\n    x: u8,\n) -> u8\nwhere\n    u8: Copy,\n{\n    x\n}\n\npub static C: [u8; 1] = [\n    1,\n];\n";
    assert_eq!(items(one, two), Some(format!("{one}{two}")));
    let (one, two) = (one.trim_start(), two.trim_start());
    assert_eq!(items(one, two), Some(format!("{one}\n{two}")));
    let stops = [
        "",
        // a part of an item, at its end or its start
        "    let y = 2;\n}\n",
        "fn c() {\n",
        "fn c() {}\n\n// Catches the next\n",
        "fn c() {\nlet y = 2;\n}\n",
        // no item, a macro, one of no name, a name ours has
        "check!(a);\n",
        "#[macro_use]\nmod c;\n",
        "const;\n",
        "struct a;\n",
    ];
    for side in stops {
        assert_eq!(items(one, side), None, "{side}");
    }
}

// The merge that stands in for git's, of sides that each differ in one passage: the text before it and after it, and its three sides.
fn met(sides: [&str; 3]) -> Result<String, String> {
    let sides = sides.map(str::to_owned);
    let merge = |laid: &[String]| -> Result<(String, &'static str), String> {
        let lines: Vec<Vec<&str>> = laid
            .iter()
            .map(|s| s.split_inclusive('\n').collect())
            .collect();
        let same = |n: &usize| {
            lines
                .iter()
                .all(|l| l.get(*n).is_some_and(|x| Some(x) == lines[0].get(*n)))
        };
        let head = (0..lines[0].len()).take_while(same).count();
        let back = |n: &usize| {
            lines.iter().all(|l| {
                l.len() > head + n && l[l.len() - 1 - n] == lines[0][lines[0].len() - 1 - n]
            })
        };
        let tail = (0..lines[0].len()).take_while(back).count();
        let [base, ours, theirs] =
            [0, 1, 2].map(|n: usize| lines[n][head..lines[n].len() - tail].concat());
        let text = names(&ours, &base, &theirs).ok_or(base)?;
        let end = lines[0].len() - tail;
        Ok((
            lines[0][..head].concat() + &text + &lines[0][end..].concat(),
            "a rule",
        ))
    };
    merged(&sides, &merge).map(|(text, _)| text)
}

// Catches a passage inside an import laid over several lines stopped, as S1776's was, and an import no conflict touched laid on one line.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
#[test]
fn an_import_over_several_lines_is_merged_as_one() {
    let other = "use b::{\n    c::{\n        D,\n        E,\n    },\n    f,\n};\n\n";
    let file = |names: &str| format!("{other}use a::{{\n    {names},\n}};\n\nfn g() {{}}\n");
    let (base, ours, theirs) = (
        file("one, two,\n    three"),
        file("one, three"),
        file("one, two,\n    three, T"),
    );
    assert_eq!(
        met([&base, &ours, &theirs]),
        Ok(format!("{other}use a::{{one, three, T}};\n\nfn g() {{}}\n"))
    );
    // text that only looks like one stands as it is, and so does one that never ends
    let odd = "use the {\nword!\n};\nuse a::{\n";
    let [base, ours, theirs] = ["use a::b;\n", "use a::{b, c};\n", "use a::{b, d};\n"];
    assert_eq!(
        met([base, ours, theirs]
            .map(|s| format!("{s}{odd}"))
            .each_ref()
            .map(|s| &**s)),
        Ok(format!("use a::{{b, c, d}};\n{odd}"))
    );
}

// Catches S2428's: one side took out an import that the other wrote a further use of, so the merge did not compile. A use that the side
// without the import has too, here a method of the name, is none.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
#[test]
fn an_import_taken_out_while_the_other_side_uses_it_anew_stops() {
    let file = |import: &str, uses: &str| {
        format!("use a::{{{import}}};\n\n// Ran is said here\nfn g() {{\n{uses}}}\n")
    };
    let base = file("b, Ran", "    x.b();\n");
    let took = file("b, c", "    x.b();\n");
    let whole = |import: &str| file(import, "    x.b();\n");
    assert_eq!(
        met([&base, &whole("b, d, Ran"), &took]),
        Ok(whole("b, c, d"))
    );
    let lines = [
        "use a::b;\nfn g() {}\n",
        "use a::b;\nuse a::d;\nfn g() {}\n",
    ];
    assert!(met([lines[0], lines[1], lines[1]]).is_ok());
    // the same merge, its other passage one that git settled: ours names `Ran` once more
    let sides = [base, file("b, d, Ran", "    Ran::new();\n"), took].to_vec();
    let text = file("b, c, d", "    Ran::new();\n");
    assert_eq!(
        merged(&sides, &|_| Ok((text.clone(), "a rule"))),
        Err("one side took out the import of `Ran`, which the other names anew".to_owned())
    );
}

// Catches an attribute above a passage given to another declaration, which the passage alone does not show: `#[cfg(test)]` over `mod tests;`
// went to a module that the other side added, and `tests` into every build (found by S3561's plan review).
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
#[test]
fn a_declaration_under_an_attribute_or_a_comment_stops() {
    for above in [
        "#[cfg(test)]",
        "#[cfg(\n    test\n)]",
        "// what it is",
        "/* what it is */",
    ] {
        let met = |sides: [&str; 3]| {
            met(sides
                .map(|s| format!("{above}\n{s}"))
                .each_ref()
                .map(|s| &**s))
        };
        let stops = [
            [
                "mod tests;\n",
                "mod testkit;\nmod tests;\n",
                "mod alpha;\nmod tests;\n",
            ],
            [
                "mod testkit;\n",
                "pub(crate) mod testkit;\n",
                "mod testkit;\nmod walk;\n",
            ],
            ["use a::B;\n", "use a::{B, C};\n", "use a::B;\nuse a0::Z;\n"],
            [
                "use a::{\n    B,\n};\n",
                "use a::{\n    B, C,\n};\n",
                "use a::{\n    B, D,\n};\n",
            ],
        ];
        for sides in stops {
            assert!(met(sides).is_err(), "{above} {sides:?}");
        }
        // what stands under that one, or a blank line below the comment, is merged, and no mark is left
        let sides = [
            "mod a;\nmod b;\n",
            "mod a;\nmod b;\nmod c;\n",
            "mod a;\nmod b;\nmod d;\n",
        ];
        assert_eq!(
            met(sides),
            Ok(format!("{above}\nmod a;\nmod b;\nmod c;\nmod d;\n"))
        );
        let apart = ["\nmod b;\n", "\nmod a;\nmod b;\n", "\nmod b;\nmod c;\n"];
        assert_eq!(
            met(apart),
            Ok(format!("{above}\n\nmod a;\nmod b;\nmod c;\n"))
        );
    }
    // a whole item both added may hold such a declaration
    let held = "#[cfg(test)]\n\u{1}mod tests;\n";
    assert_eq!(
        items(held, "fn a() {}\n"),
        Some(format!("{held}\nfn a() {{}}\n"))
    );
}
