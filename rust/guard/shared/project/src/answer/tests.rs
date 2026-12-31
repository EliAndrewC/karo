// Tests of the one form of answer.

use super::{mended, read, told, Answer, End};

fn of(package: &str, end: End) -> (String, End) {
    (package.to_owned(), end)
}

// Catches a failed test's name lost between the runner that writes the form and what reads it, a name with spaces among them, and a red
// whose tests are not named taken for one that names them all.
#[test]
fn what_a_runner_tells_is_read_back_whole() {
    let failed = vec!["a::b".to_owned(), "src/lib.rs - parse (line 3)".to_owned()];
    let ends = [
        of("tools/a", End::Passed),
        of("tools/b", End::Failed(failed.clone())),
        of("tools/c", End::Passed),
        of("tools/d", End::Broke),
        of("tools/e", End::NotRun),
        of("tools/f", End::Failed(Vec::new())),
        of("tools/g", End::Part),
    ];
    let text = told("test", &ends);
    let want = "answer: test passed\ttools/a\ttools/c\nanswer: test part\ttools/g\nanswer: test not-run\ttools/e\nanswer: test failed\ttools/b\ta::b\tsrc/lib.rs - parse (line 3)\nanswer: test broke\ttools/d\nanswer: test broke\ttools/f\nanswer: test done 7\n";
    assert_eq!(text, want);
    let among = format!("words of its own\n{text}{}more\n", told("lint", &[]));
    let all = read(&among).unwrap();
    let got = |package: &str| all.iter().find(|a| a.package == package).cloned();
    let one = |package: &str, end: End| {
        Some(Answer {
            step: "test".to_owned(),
            package: package.to_owned(),
            end,
        })
    };
    assert_eq!(all.len(), 7);
    assert_eq!(got("tools/c"), one("tools/c", End::Passed));
    assert_eq!(got("tools/b"), one("tools/b", End::Failed(failed)));
    assert_eq!(got("tools/e"), one("tools/e", End::NotRun));
    assert_eq!(got("tools/g"), one("tools/g", End::Part));
    assert_eq!(got("tools/f"), one("tools/f", End::Broke));
    assert_eq!(read(&told("lint", &[])), Some(Vec::new()));
}

// Catches a run that was cut short, or that says nothing in the form, read as one with nothing failed.
#[test]
fn an_answer_that_is_not_whole_is_none() {
    for text in [
        "",
        "3 passed\n",
        "answer: test passed\ta\n",
        "answer: test passed\ta\nanswer: test done 2\n",
        "answer: test passed\ta\nanswer: lint done 1\n",
        "answer: test done 0\nanswer: test broke\ta\n",
        "answer: test failed\ta\nanswer: test done 1\n",
        "answer: test maybe\ta\nanswer: test done 1\n",
        "answer: test\nanswer: test done 0\n",
        "answer: test done many\n",
    ] {
        assert_eq!(read(text), None, "{text}");
    }
}

// Catches a test that the package lacks read as one that passed, a failure still told after the test passed when it was run again, and one
// that did not pass lost with it.
#[test]
fn a_later_answer_of_a_package_stands_in_place_of_the_earlier_one() {
    let two = vec!["t::x".to_owned(), "t::y".to_owned()];
    let first = told(
        "test",
        &[
            of("a", End::Failed(two.clone())),
            of("b", End::Failed(vec!["u::z".to_owned()])),
            of("c", End::Broke),
        ],
    );
    let ends = |text: &str| -> Vec<(String, End)> {
        let all = read(text).unwrap();
        all.into_iter().map(|a| (a.package, a.end)).collect()
    };
    let later = mended(&first, &|p, t| p == "b" || t == "t::x");
    let want = [
        of("c", End::Broke),
        of("b", End::Part),
        of("a", End::Failed(vec!["t::y".to_owned()])),
    ];
    let mut got = ends(&format!("{first}{later}"));
    got.sort_by_key(|(p, _)| std::cmp::Reverse(p.clone()));
    assert_eq!(got, want);
    assert_eq!(mended(&first, &|_, _| false), "");
    // of the tests asked for by name one is not there: both lines of the package stand
    let named = [of("a", End::Lacks(two)), of("a", End::Part)];
    assert_eq!(ends(&told("test", &named)).len(), 2);
    assert_eq!(read("answer: test lacks\ta\nanswer: test done 1\n"), None);
}
