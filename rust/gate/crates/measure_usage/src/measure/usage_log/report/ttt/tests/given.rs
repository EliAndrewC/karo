use super::super::given::gave_lines;
use super::super::story::Answers;
use super::*;

// Catches a range read told as joinable though the search printed the line it reads around, and the other way about: one that the search
// before gave nothing of.
// Asserts TASK_USAGE_LOGGED.ttt_together_stands_together.
#[test]
fn a_range_waits_for_the_line_numbers_that_the_search_showed() {
    let found = "src/a.rs:190:fn turns() {\nsrc/b.rs=40=fn other() {";
    let gave = |asked: &str| gave_lines(asked, ("git grep -n fn", found), "");
    assert!(gave("sed -n 185,300p src/a.rs"));
    assert!(gave("cd src; sed -n '20,29p;185,300p' \"a.rs\" | head"));
    assert!(gave("sed -n 30,50p $D/b.rs"));
    // the range's file is a variable's, set beside it
    assert!(gave("f=src/a.rs; sed -n 185,300p $f"));
    // no line of the range, another file, another file's range beside it, and no range at all
    assert!(!gave("sed -n 191,300p src/a.rs"));
    assert!(!gave("sed -n 185,300p src/c.rs"));
    assert!(!gave("cat src/a.rs; sed -n 185,300p src/c.rs"));
    assert!(!gave("cat src/a.rs"));
    // one from the first line on needs no number
    assert!(!gave("sed -n 1,300p src/a.rs"));
    // a search of one file names none in its answer
    let one = |search: &str, text: &str, said: &str| {
        gave_lines("sed -n 5,20p a.rs", (search, text), said)
    };
    let search = "grep -n fn a.rs";
    assert!(one(search, "12:fn x() {", ""));
    assert!(!one("grep -n fn c.rs", "12:fn x() {", ""));
    // what an earlier answer showed already was no wait
    assert!(!one(search, "12:fn x() {", "12:fn x() {\n"));
    // a time, a text with a number in it, and a path with none
    for other in [
        "12:48:17 began",
        "took a.rs:12: so",
        "a.rs:fn x:",
        "a.rs:12",
    ] {
        assert!(!one(search, other, ""), "{other}");
    }
}

// Asserts TASK_USAGE_LOGGED.ttt_together_stands_together.
// Catches the rule left out of the list of turns: the read of a searched range, and the next read, whose range nothing gave.
#[test]
fn the_list_of_turns_tells_a_searched_range_as_a_wait() {
    let each = [
        ("grep -n 'fn ' a.rs", "190:fn turns() {"),
        ("sed -n 185,300p a.rs", "fn turns() {"),
        ("sed -n 400,420p a.rs", "}"),
    ];
    let mut answers = Answers::new();
    let mut agent = Agent {
        head: Head::Other,
        kind: String::new(),
        sid: String::new(),
        turns: Vec::new(),
        calls: Vec::new(),
    };
    for (from, (command, answer)) in [0.0, 10.0, 20.0].into_iter().zip(each) {
        let mut one = at(from + 1.0, from + 2.0, "Bash", command);
        one.id = command.to_owned();
        answers.insert(one.id.clone(), (answer.to_owned(), false));
        agent.calls.push(one);
        agent.turns.push(Turn {
            at: from,
            to: from + 1.0,
            ..Turn::default()
        });
    }
    let told = story::turns(&agent, &answers, &HashMap::new());
    let waits: Vec<_> = told.iter().map(|t| (t.0, t.2.as_deref())).collect();
    let lines = "the line numbers that the turn before first showed";
    assert_eq!(waits, [(2, Some(lines)), (3, None)]);
}
