// The page's looks, what a line cuts, and the text form that a model reads (S3116).

use super::super::look::{self, Look};
use super::super::whole::{self, Piece};
use super::*;

fn look() -> Look {
    let file = |id: &str, at: &str| (id.to_owned(), format!("specs/{at}/{id}.md"));
    Look {
        address: "https://x/develop/".to_owned(),
        files: HashMap::from([
            file("S24", "closed"),
            file("F532.T48", "open"),
            file("F532.T49", "open"),
            file("F88.T1", "open"),
        ]),
        targets: Helps::from([("ttt".to_owned(), "the report".to_owned())]),
    }
}

// Catches a time on a bound given to the shorter band, one colored by other than what is shown, a word or a name taken for a time, and a
// task's title colored as if its times were the report's.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_time_has_the_color_of_its_band() {
    let band = |text: &str| {
        let said = look::prose(text, &Look::default(), true);
        let at = said.split_once("class=\"t t")?.1;
        Some((at[..1].to_owned(), at[3..at.find("</span>")?].to_owned()))
    };
    let of = [
        ("under 0.1 s: x", "1", "under 0.1 s"),
        ("0.9 s", "1", "0.9 s"),
        ("1.0 s", "2", "1.0 s"),
        ("it took 9.9 s.", "2", "9.9 s"),
        ("10.0 s, side by side", "3", "10.0 s"),
        ("1 min 0 s", "4", "1 min 0 s"),
        ("9 min 59 s", "4", "9 min 59 s"),
        ("10 min 0 s", "5", "10 min 0 s"),
        ("59 min 59 s", "5", "59 min 59 s"),
        ("1 h 0 min", "6", "1 h 0 min"),
        ("(2 h 3 min)", "6", "2 h 3 min"),
    ];
    for (text, n, said) in of {
        assert_eq!(band(text), Some((n.to_owned(), said.to_owned())), "{text}");
    }
    for text in ["10 small", "T10 s", "v1.2 s", "3 of 9", "5 s-x", "12 tests"] {
        assert_eq!(band(text), None, "{text}");
    }
    let page = page::html("> one of 5 s\n\n* 5 s", &look());
    assert!(
        page.contains("<blockquote>one of 5 s</blockquote>")
            && page.contains("<li><span class=\"t t2\">5 s</span></li>")
    );
}

// Catches a number of a task with no link, one linked to another feature's task, a file's name or a number with no file taken for one, and a
// project with no address linked all the same.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_task_s_number_is_a_link_to_its_file() {
    let said = |text: &str| look::prose(text, &look(), false);
    let link =
        |at: &str, text: &str| format!("<a href=\"https://x/develop/specs/{at}.md\">{text}</a>");
    let (closed, one, two) = (
        link("closed/S24", "S24"),
        link("open/F532.T48", "F532.T48"),
        link("open/F532.T49", "T49"),
    );
    assert_eq!(said("S24, (S24)."), format!("{closed}, ({closed})."));
    assert_eq!(said("F532.T48,T49"), format!("{one},{two}"));
    assert_eq!(
        said("532 T48, T49 & S9"),
        format!("{}, {two} &amp; S9", link("open/F532.T48", "532 T48"))
    );
    assert_eq!(said("088 T1"), link("open/F88.T1", "088 T1"));
    for text in [
        "XS24",
        "S24-x",
        "s24",
        "S",
        "F532",
        "532 tests",
        "F532.T",
        "F532.T48x",
        "12 T1",
        "S24_a",
    ] {
        assert_eq!(said(text), text);
    }
    assert_eq!(
        look::coded("S24", &look()),
        format!("<code>{closed}</code>")
    );
    let root = TempDir::new("ttt-look");
    assert!(Look::of(&root, Helps::new()).files.is_empty());
}

// Catches a file or a target of `make` left in the words' own face, and a word with a sign in it taken for a file.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn files_and_targets_stand_in_code() {
    let said = |text: &str| look::prose(text, &look(), false);
    assert_eq!(
        said("writing a.rs, b.md: 'make ttt' (rust/gate/src)"),
        "writing <code>a.rs</code>, <code>b.md</code>: '<code>make ttt</code>' (<code>rust/gate/src</code>)"
    );
    // a file named for a task is a file
    assert_eq!(said("S24.md"), "<code>S24.md</code>");
    for text in [
        "and/or",
        "make it so",
        ".rs",
        "https://x/a/b.md",
        "e.g. this",
    ] {
        assert_eq!(said(text), text);
    }
    let page = page::html("a ` b **c\n\n**d `e** f` g**", &look());
    assert!(page.contains("<p>a ` b <b>c</b></p>"), "{page}");
    assert!(
        page.contains("<p><b>d <code>e** f</code> g</b></p>"),
        "{page}"
    );
}

// Catches a command lost where its line is cut, one that the page would run as its own, its lines run together, and its marks shown in the
// terminal.
// Asserts TASK_USAGE_LOGGED.ttt_shows_where_time_goes.
#[test]
fn what_a_line_cuts_stands_whole_behind_it() {
    let all = "perl -e '\n<b>x</b> `y` **z**\u{E002}'\n";
    let line = format!("* 0.8 s: changing files ({})", whole::kept("`perl`", all));
    let want = "<li><span class=\"t t1\">0.8 s</span>: changing files (<span class=\"cut\" tabindex=\"0\"><code>perl</code><span class=\"all\">\
        perl -e '\n&lt;b&gt;x&lt;/b&gt; `y` **z**'</span></span>)</li>\n";
    let page = page::html(&line, &Look::default());
    assert!(page.contains(want), "{page}");
    assert_eq!(whole::shown(&line), "* 0.8 s: changing files (`perl`)");
    let long = "ab ".repeat(9);
    assert_eq!(whole::shown(&whole::first(&long, 4)), "ab a...");
    assert_eq!(
        whole::pieces(&whole::first(&long, 4)),
        [Piece::Cut("ab a...", long.trim().to_owned())]
    );
    assert_eq!(whole::first("ab...", 9), "ab...");
    let text = format!("x {} x", whole::kept("x", "x"));
    assert_eq!(
        whole::turned(&text, "x", "y"),
        format!("y {} y", whole::kept("x", "x"))
    );
}

// Catches one command of a row told as all of them, a row of two programs with the one's command behind the other, and a row with no program
// named that keeps nothing.
// Asserts TASK_USAGE_LOGGED.ttt_shows_where_time_goes.
#[test]
fn a_row_keeps_every_command_it_stands_for() {
    let of = |row: &str| {
        let calls = [
            at(0.0, 4.0, "Bash", "python3 /tmp/x.py 1"),
            at(0.0, 4.0, "Bash", "python3 /tmp/x.py 2"),
            at(0.0, 4.0, "Bash", "bash -c $B"),
            at(0.0, 4.0, "Bash", "python3 /tmp/z.py"),
        ];
        let agent = Agent {
            head: Head::Other,
            kind: String::new(),
            sid: String::new(),
            turns: vec![Turn {
                to: 4.0,
                ..Turn::default()
            }],
            calls: calls.to_vec(),
        };
        let told = story::stretches(&agent, &[], &[], (&Scripts::new(), &Helps::new()));
        let shown: Vec<String> = told.iter().map(|s| s.shown(row)).collect();
        shown.concat()
    };
    let script = "running a script of its own";
    let x = whole::kept("`x.py`", "python3 /tmp/x.py 1\n\npython3 /tmp/x.py 2");
    let y = whole::kept("`z.py`", "python3 /tmp/z.py");
    assert_eq!(
        of(&format!("{script} (`x.py`) beside {script} (`z.py`)")),
        format!("{script} ({x}) beside {script} ({y})")
    );
    let unsaid = calls::UNSAID;
    assert_eq!(of(unsaid), whole::kept(unsaid, "bash -c $B"));
    assert_eq!(of("formatting"), "formatting");
}

fn cli_of(w: &World, args: &[&str]) -> Reply {
    w.ask(args, &some_sizes)
}

// Catches a first level that holds a small step or lacks a step, a step asked for that comes with another's lines, a command cut in the
// text form, and an answer that does not say what to ask where there is none.
// Asserts TASK_USAGE_LOGGED.ttt_page_for_the_gm.
#[test]
fn a_model_reads_the_steps_first_and_one_step_whole() {
    let w = known();
    let said = cli_of(&w, &[]).stdout;
    let name = said
        .split("make ttt TEXT=")
        .nth(1)
        .unwrap()
        .lines()
        .next()
        .unwrap();
    let first = cli_of(&w, &["--text", name, "--full"]).stdout;
    let own = section(&first, "2m30s F494.T1");
    let want = "2m30s F494.T1 (2 crates changed; 30 lines of code, 40 of tests, 5 other)
The task, as it was filed:
> a tool, made faster: and more words
What it took:
- 10 turns of the model: 9 of the task's builders, told below, and 1 of the reviewers they started
";
    assert!(own.starts_with(want), "{first}");
    let want = "
What happened, in order:
1. 18.0s 3t: reading the task and the code
2. 1m27s 2t 1c 1r: first version of the change, then compiling and running 12 tests
3. 23.0s 1t 1c: compiling the code (it found faults)
4. 4.0s 1t: running the project's checks (this code was tested before, so no test ran)
5. 8.0s 1t: handing in
6. 10.0s 1t: telling the scheduler and the session how it went
Turns that could have been one with the turn before, in one command: 2 of 7 (by rule: they use nothing that its answer first showed)
- turn 3: reading other.md; it could have gone with the turn before
- turn 5: running tests; it could have gone with the turn before
Steps inside one command that ran one at a time, and could have run at the same time as others (each added up over the builder's commands):
- 1.0s formatting
- 2.0s looking for Rust files that nothing uses
";
    assert!(!first.contains(text::WAITED), "{first}");
    assert!(own.contains(want), "{own}");
    assert!(
        first.contains("\neach task | F494.T1 | F494.T2\ntime | 2 min 30 s | 9 min 0 s\n"),
        "{first}"
    );
    let step = cli_of(
        &w,
        &[
            "--text",
            &format!("/x/{name}.html"),
            "--step",
            "F494.T1.1",
            "--full",
        ],
    )
    .stdout;
    assert_eq!(step, "1. 18.0s 3t: reading the task and the code\n - 9.0s reading and searching files\n - 9.0s the model working out what to read, and writing the commands\n");
    let last = cli_of(&w, &["--text", name, "--step", "F494.T1.6", "--full"]).stdout;
    assert!(
        last.ends_with(" 2.0s starting the program that promotes staging to develop\n"),
        "{last}"
    );
    let task = cli_of(&w, &["--text", name, "--step", "F494.T1", "--full"]).stdout;
    assert!(
        task.starts_with("## 2m30s F494.T1 (") && task.contains("\n- turn 5: running tests; "),
        "{task}"
    );
    for step in ["F494.T1.7", "S9", "F494.T9.1"] {
        let got = cli_of(&w, &["--text", name, "--step", step]);
        assert!(
            got.code == 1 && got.stderr.contains("names no task or step told there"),
            "{step}"
        );
    }
    let gone = cli_of(&w, &["--text", "2026-12-30T072000Z-to-2026-12-30T075000Z"]).stderr;
    assert!(
        gone.contains("make ttt SINCE=2026-12-30T07:20:00Z UNTIL=2026-12-30T07:50:00Z writes one"),
        "{gone}"
    );
    assert!(cli_of(&w, &["--step", "S9"])
        .stderr
        .contains("SINCE=<UTC> UNTIL=<UTC>"));
}

// Catches a row, a note, a list or a command that the page tells and the text form does not, and a mark of the page's form left in it.
// Asserts TASK_USAGE_LOGGED.ttt_page_for_the_gm.
#[test]
fn the_text_form_loses_nothing_of_the_page() {
    let mut commands = 0;
    for w in [known(), two_builders()] {
        let full = w.marked(&some_sizes);
        let tasks = full.lines().filter_map(|l| l.strip_prefix("## "));
        let tasks = tasks.filter_map(|t| t.split_once(": ")?.1.split_whitespace().next());
        let of = |asked: &str| text::form(&full, "x", (asked, true)).unwrap();
        let steps = tasks.fold(of(""), |out, task| out + &of(task.trim_end_matches(',')));
        for line in full
            .lines()
            .filter(|l| !l.is_empty() && !l.starts_with("|---"))
        {
            for piece in whole::pieces(line) {
                if let Piece::Cut(_, all) = piece {
                    commands += 1;
                    assert!(
                        all.lines().all(|l| steps.contains(&format!("| {l}\n"))),
                        "{all}"
                    );
                }
            }
            let line = whole::shown(line).replace(['`', '*'], "");
            let line = line.trim_matches(['|', '#', '>', ' ']);
            // what follows the time, and stands before the counts
            let said = line.split_once(": ").map_or(line, |l| l.1);
            let said = if said.ends_with(", side by side:") {
                "side by side:"
            } else {
                said
            };
            let said = said
                .rsplit_once(" (")
                .filter(|(_, n)| n.contains(" turn"))
                .map_or(said, |l| l.0);
            assert!(steps.contains(said), "{said}\n{steps}");
        }
        assert!(
            !steps.contains("**") && !steps.contains(|c| ('\u{E000}'..='\u{E005}').contains(&c))
        );
    }
    assert!(commands > 0);
}

// Catches a page with no link though the project names its address, and one whose folded command or link is in the text form.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way, TASK_USAGE_LOGGED.ttt_page_for_the_gm.
#[test]
fn the_page_links_where_the_project_says_it_is_read() {
    let w = known();
    let names = "[addresses]\ndevelop = \"https://x/develop/\"\n";
    put(&w.dir.join("root/.settings/project/names.toml"), names);
    let said = w.ask(&[], &some_sizes).stdout;
    let at = said.trim_end().rsplit("file://").next().unwrap();
    let page = std::fs::read_to_string(at).unwrap();
    let link = "<a href=\"https://x/develop/specs/closed/F494.T1.md\">F494.T1</a>";
    assert!(
        page.contains(&format!("</span>: {link} (2 crates changed")),
        "{page}"
    );
    let name = at.rsplit('/').next().unwrap();
    for more in [&[][..], &["--full"], &["--step", "F494.T1", "--full"]] {
        let text = cli_of(&w, &[&["--text", name], more].concat()).stdout;
        assert!(
            text.contains("F494.T1") && !text.contains("https:") && !text.contains("</"),
            "{text}"
        );
    }
}

// THE GM, 2026-12-30 (S3124): "can you make the long lines easier to read".
// Catches a bullet that takes two lines of the page, one whose cut part cannot be read whole, a time or the counts of a step cut off with it, and
// a command's own whole lost where its line is cut again.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn a_bullet_of_the_page_is_one_line_with_the_rest_behind_it() {
    let short = "**1.0 s: `make x`** (1 turn)";
    assert_eq!(whole::fitted(short, 24), short);
    let step = "**18.0 s: reading the task, then `make static` and more** (3 turns)";
    let all = "18.0 s: reading the task, then make static and more (3 turns)";
    let cut = |shown: &str| format!("**18.0 s: {}** (3 turns)", whole::kept(shown, all));
    assert_eq!(whole::fitted(step, 48), cut("reading the task, then..."));
    assert_eq!(whole::fitted(step, 39), cut("reading the task..."));
    // a mark that the cut leaves open is closed
    assert_eq!(
        whole::fitted(step, 56),
        cut("reading the task, then `make`...")
    );
    let command = whole::kept("one two three", "one two three four");
    let held = |all: &str| format!("0.8 s: by `perl`: {}", whole::kept("one two...", all));
    let row = format!("0.8 s: by `perl`: {command}");
    assert_eq!(whole::fitted(&row, 27), held("one two three four"));
    // what stood after the cut, a command among it, is behind it too
    let row = format!("{row} beside {}", whole::kept("`b`", "b 1\nb 2"));
    let all = "0.8 s: by perl: one two three beside b\n\none two three four\n\nb 1\nb 2";
    assert_eq!(whole::fitted(&row, 27), held(all));
    let kept = format!(
        "0.8 s: {} and all the others",
        whole::kept("one", "one two")
    );
    let rest = whole::kept(" and all...", "0.8 s: one and all the others");
    assert_eq!(
        whole::fitted(&kept, 24),
        format!("0.8 s: {}{rest}", whole::kept("one", "one two"))
    );
    // the page asks it of each bullet, by its depth
    let long = "word ".repeat(60);
    for deep in 1..=6 {
        let line = format!("{}* 9.0 s: {long}", "  ".repeat(deep - 1));
        let page = page::html(&line, &Look::default());
        let li = page.split("<li>").nth(1).unwrap();
        let shown = li.split("<span class=\"all\">").next().unwrap();
        let words = shown.matches("word").count();
        assert!(
            words * 5 + 10 <= look::line(deep, false) && words > 15,
            "{deep}: {words}"
        );
    }
}
