use karo_project::answer::{told, End};

use super::{failed, red};

fn of(package: &str, end: End) -> (String, End) {
    (package.to_owned(), end)
}

fn names(names: &[&str]) -> End {
    End::Failed(names.iter().map(|n| (*n).to_owned()).collect())
}

// Catches a failed test missed in an output of several packages of any language, or one read from a runner's own words.
// Asserts RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop.
#[test]
fn each_failed_test_is_read_by_its_package_and_name() {
    let ends = [
        of("shop/a", names(&["test_x.py::list", "test_x.py::bare"])),
        of("shop/b", names(&["list"])),
        of("shop/c", End::Passed),
    ];
    let said = format!("FAILED other::words\n{}", told("test", &ends));
    let read = failed(&said).unwrap();
    let read: Vec<(&str, &str)> = read
        .iter()
        .map(|f| (f.dir.as_str(), f.name.as_str()))
        .collect();
    let want = [
        ("shop/a", "test_x.py::list"),
        ("shop/a", "test_x.py::bare"),
        ("shop/b", "list"),
    ];
    assert_eq!(read, want);
    assert_eq!(red(&said), ["shop/a", "shop/b"]);
    // a lint's red is reported alone, and is none of them
    let lint = told("lint", &[of("shop/a", End::Broke)]);
    assert_eq!(failed(&format!("{said}{lint}")).unwrap().len(), 3);
    assert_eq!(red(&lint), Vec::<String>::new());
}

// Catches an output with a red that is no failed test's, or that was cut short, read as if every failure were there.
// Asserts RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop.
#[test]
fn an_output_not_read_whole_is_none() {
    let one = of("a", names(&["t"]));
    let whole = told("test", &[one.clone()]);
    assert!(failed(&whole).is_some());
    let broke = told("test", &[one, of("b", End::Broke)]);
    let compile = told("compile", &[of("b", End::Broke)]);
    let cut = whole.replace("answer: test done 1\n", "");
    for said in [
        broke.as_str(),
        &format!("{whole}{compile}"),
        &cut,
        &told("test", &[of("a", End::Passed)]),
        "make: *** [Makefile:1: rust-test] Error 1\n",
    ] {
        assert_eq!(failed(said), None, "{said}");
    }
    assert_eq!(red(&broke), ["a", "b"]);
    // names red in a step that runs no test are no failed tests
    let other = told("compile", &[of("b", names(&["t"]))]);
    assert_eq!(failed(&format!("{whole}{other}")), None);
}
