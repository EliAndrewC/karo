// Tests of the one form of answer.

use super::{read, told, Answer, End};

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
