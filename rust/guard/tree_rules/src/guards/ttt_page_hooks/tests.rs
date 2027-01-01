// The decider on the calls it is for; `tests/hooks/test-ttt-page-hooks.sh` drives the hook itself.

use serde_json::{json, Value};

use super::{decide, shows};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;

const P: &str = "/karo/.git/karo-ttt-pages/ttt.2026-12-30T072000Z-to-2026-12-30T075000Z.html";
const NAME: &str = "ttt.2026-12-30T072000Z-to-2026-12-30T075000Z";

fn ask(tool: &str, input: &Value) -> Vec<Answer> {
    karo_os::log::quiet();
    let event = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": tool, "tool_input": input, "cwd": "/karo"}),
    };
    decide(&event, &Session::from_input(&event.input))
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

// Catches a form of reading a page that goes by: each stood in a transcript of 2026-12-30, or is the same with another program.
// Asserts REPORT_TO_GM_READS_ALONE.text_form_for_models.
#[test]
fn a_command_that_shows_a_page_is_told_with_its_name() {
    let d = "/karo/.git/karo-ttt-pages";
    let one = [
        format!("cat {P}"),
        format!("P={P}; sed 's/<[^>]*>//g' $P | head"),
        format!("cd /karo; P={P}; Q=1; grep -c '0 turns' \"${{P}}\""),
        format!("python3 - <<'E'\nimport re\ns=open('{P}').read()\nE"),
        format!("cat > /tmp/txt.py <<'E'\ns=open('{P}').read()\nE\npython3 /tmp/txt.py"),
        format!("python3 -c \"print(open('{P}').read())\""),
        format!("cd {d} && head -c 900 {NAME}.html"),
        format!("for f in {P}; do cat $f; done"),
        format!("X=1 timeout 9 less {P}"),
        // the folder apart from the page's name, and a shell's own script
        format!("python3 - <<'E'\nfor p in ['{P}']:\n    print(open(os.path.join(p)).read())\nE"),
        format!("bash <<'E'\ncat {P}\nE"),
        format!("cat > /tmp/r.sh <<'E'\nhead {P}\nE\n. /tmp/r.sh"),
        format!("bash -c 'cat {P}'"),
    ];
    for cmd in one {
        assert_eq!(shows(&cmd, "/karo").as_deref(), Some(NAME), "{cmd}");
    }
    let several = [
        format!("cat {d}/*.html"),
        format!("grep -rl S2457 {d}"),
        format!("cat {d}/ttt.2026-12-30*"),
        format!("python3 - <<'E'\nD='{d}'\np = D + '/{NAME}.html'\nprint(open(p).read())\nE"),
    ];
    for cmd in several {
        assert_eq!(shows(&cmd, "/karo").as_deref(), Some(""), "{cmd}");
    }
    assert_eq!(shows("cat a.html", d).as_deref(), Some("a"));
}

// Catches a page sent to another report's command, a new report whose page the guard does not know, and a page of before S3380, whose name has no
// make, sent to a make that there is not.
// Asserts REPORT_TO_GM_READS_ALONE.text_form_for_models.
#[test]
fn a_page_is_sent_to_the_make_that_its_name_opens_with() {
    let d = "/karo/.git/karo-ttt-pages";
    let read = |name: &str| ask("Read", &json!({"file_path": format!("{d}/{name}.html")}));
    let new = [
        "promotion-report.2026-12-30T072000Z-to-2026-12-30T075000Z-2",
        "validation-report.check-12",
        "usage-report.24h",
    ];
    for name in new {
        let make = name.split('.').next().unwrap();
        let got = read(name);
        assert!(refused(&got, &format!("    make {make} TEXT={name}\n")));
        assert!(!refused(&got, "<report>"));
    }
    let old = read("promotions-2026-12-30");
    assert!(refused(&old, "make <report> TEXT=promotions-2026-12-30\n"));
}

// Catches a refusal of correct work: a listing, a size, a mention, the text files, a note or a script that only holds the path.
// Asserts REPORT_TO_GM_READS_ALONE.text_form_for_models.
#[test]
fn a_listing_a_mention_and_the_text_form_pass() {
    let d = "/karo/.git/karo-ttt-pages";
    let pass = [
        "cat a.html".to_owned(),
        format!("ls -la {d}; wc -m {P}; rm {P}"),
        "grep -rn 'karo-ttt-pages' rust/ docs/".to_owned(),
        format!("grep -rn '{P}' /tmp/notes"),
        format!("cat {d}/{NAME}.txt; cat {d}/{NAME}-steps.txt"),
        format!("cat > /tmp/notes.md <<'E'\nthe page: {P}\nE\necho done"),
        format!("git commit -m 'reads {P}'"),
        format!("cat 'an unclosed {P}"),
        format!("python3 - <<'E'\nimport os\nprint(os.listdir('{d}'))\nE"),
        "make ttt SINCE=24h; cat <<< x; cat <<\nkaro-ttt-pages".to_owned(),
        format!("export KEPT={d};"),
        "python3 - <<'E'\nopen('t.rs','w').write('join(\"karo-ttt-pages/old.html\")')\nE"
            .to_owned(),
        // S3231's refused call: a script that writes Rust tests, their text holding the folder and a page's ending
        "cat > /tmp/t.pl <<'E'\nopen F,'>>form.rs'; print F <<'R';\nlet t = read_to_string(at.replace(\".html\", end));\nassert!(tried.contains(\"/s9-ttt/karo-ttt-pages/\"));\nR\nE\nperl /tmp/t.pl".to_string(),
        format!("python3 - <<'E'\nopen('t.rs','w').write('const P: &str = \"{P}\";')\nE"),
        format!("perl -pi -e 's|OLD|const P: &str = \"{P}\";|' t.rs"),
        format!("bash <<'E'\nls {P}\nE"),
    ];
    for cmd in pass {
        assert_eq!(shows(&cmd, "/karo"), None, "{cmd}");
    }
}

// Catches a refusal that does not say how the same report is read, a file tool let through, and an escape that is only mentioned.
// Asserts REPORT_TO_GM_READS_ALONE.text_form_for_models.
#[test]
fn the_refusal_names_the_text_form_and_the_escape_states_its_reason() {
    let got = ask("Read", &json!({"file_path": P}));
    let held = refused(&got, &format!("make ttt TEXT={NAME}\n"));
    assert!(held, "{got:?}");
    let d = "/karo/.git/karo-ttt-pages";
    let got = ask("Grep", &json!({"path": d, "pattern": "x"}));
    let held_2 = refused(&got, "make <report> TEXT=<the page's name>\n");
    assert!(held_2, "{got:?}");
    assert!(ask("Grep", &json!({"path": d, "pattern": "x", "glob": "*.txt"})).is_empty());
    assert!(ask("Read", &json!({"file_path": format!("{d}/{NAME}.txt")})).is_empty());
    let bash = |cmd: String| ask("Bash", &json!({"command": cmd}));
    assert!(bash(format!("TTT_PAGE_OK=\"looking at its colors\" cat {P}")).is_empty());
    assert!(refused(
        &bash(format!("cat {P} # TTT_PAGE_OK")),
        "with no reason given"
    ));
    assert!(refused(
        &bash(format!("cat {P}; echo 'TTT_PAGE_OK=\"a mention only\"'")),
        "ttt-page"
    ));
    karo_os::log::quiet();
    let event = Event {
        name: "PreToolUse".to_owned(),
        input: json!({}),
    };
    assert!(decide(&event, &Session::from_input(&event.input)).is_empty());
}

// Would catch: a `<<` that opens no here-document swallowing the command after it, which then shows a page unseen.
// Asserts REPORT_TO_GM_READS_ALONE.no_line_asked_about.
#[test]
fn a_here_document_with_no_word_takes_no_lines() {
    let (bare, bodies) = super::bodies("echo \"<<$x\"\nls");
    assert!(bodies.is_empty() && bare.contains("ls"), "{bare}");
}
