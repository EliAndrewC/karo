// What each type of agent used, on transcripts laid out by hand whose answers are known. The words of the tracked files are asserted nowhere: they are
// free to change with no test run.

use std::time::{Duration, SystemTime};

use karo_os::iso::utc;
use karo_os::tempdir::TempDir;

use super::super::super::tests::{brief_at, put, row, said, NOW};
use super::super::super::FILE as LOG;
use super::super::on_keys::tests::{days, paid};
use super::*;

// The stretch, two hours, and the time of the asking, two hours after it.
const FROM: &str = "2026-12-19T14:00:00Z";
const TO: &str = "2026-12-19T16:00:00Z";
const LATER: u64 = NOW + 4 * 3600;
const OPUS: &str = "claude-opus-5-5";

const PLAIN: &str = "{{ hours }} h {{ points }} {{ why }} {{ asked }} keys {{ on_keys }} {{ more }}
{% for u in unseen %}
unseen {{ u.hour }}
{% endfor %}

{% for l in lines %}
{{ l.kind }} {{ l.name }}|{{ l.share }}|{{ l.points }}|{{ l.runs }}
{% for r in l.types %}
- {{ r.name }}: {{ r.words }}|{{ r.share }}|{{ r.points }}|{{ r.runs }}
{% endfor %}
{% endfor %}
{% for k in kinds %}
{{ k.name }} {{ k.share }}
{% endfor %}
{% for m in models %}
{{ m.name }} {{ m.share }}
{% endfor %}
{{ unpriced|length }}
";
const GROUPS: &str = "[builders]
Lane = \"the lane\"
[[group]]
title = \"First\"
[group.types]
plan-review = \"reads plans\"
[[group]]
title = \"Last\"
[group.types]
close-out = \"closes\"
\"short question\" = \"asks\"
\"started as no agent\" = \"none\"
";

// A message `id` of `model` at `t` that wrote `out` tokens.
fn message(t: u64, id: &str, model: &str, out: u64) -> String {
    let message = json!({"id": id, "model": model, "usage": {"output_tokens": out}});
    row(
        t,
        json!({"type": "assistant", "entrypoint": "sdk-cli", "message": message}),
    )
}

// What git answers for the types of the three tasks briefed below, the only thing asked of it.
fn grep(_: &Path, words: &[&str]) -> String {
    let files = ["specs/*/F537.T4.md", "specs/*/S7.md", "specs/*/S8.md"];
    assert!(words.ends_with(&files), "{words:?}");
    "staging:specs/open/standalone-tasks/S7.md:type: Lane, Speed-up
staging:specs/open/features/537-x/tasks/F537.T4.md:type: Rule text
staging:specs/open/standalone-tasks/S8.md:type:
"
    .to_owned()
}

// A repository that is its own home directory, its templates printing each row plainly.
struct World(TempDir);

impl World {
    fn new(name: &str) -> Self {
        let world = Self(TempDir::new(name));
        world.put(".git/HEAD", "ref: refs/heads/main\n");
        world.words(PLAIN, GROUPS);
        world.put(".claude/settings.json", "{\"cleanupPeriodDays\": 10}");
        world
    }

    fn put(&self, at: &str, text: &str) {
        put(&self.0.join(at), text);
    }

    fn words(&self, text: &str, groups: &str) {
        for name in [FORM.page, FORM.text] {
            self.put(&format!("{}/{name}", template::DIR), text);
        }
        self.put(WORDS.at, groups);
    }

    // A transcript, last written at [`LATER`].
    fn transcript(&self, path: &str, rows: &[String]) {
        let at = self.0.join(".claude/projects").join(path);
        put(&at, &rows.join("\n"));
        let file = std::fs::File::options().write(true).open(&at).unwrap();
        let written = SystemTime::UNIX_EPOCH + Duration::from_secs(LATER);
        file.set_modified(written).unwrap();
    }

    fn ask_at(&self, now: u64, words: &[&str]) -> Reply {
        let root = self.0.path().display().to_string();
        let words = ["--root", &root].into_iter().chain(words.iter().copied());
        let words: Vec<String> = words.map(str::to_owned).collect();
        answered(&words, (self.0.path(), now), &grep)
    }

    // The text form of the report from `since` to [`TO`], asked at `now`.
    fn report(&self, now: u64, since: &str) -> String {
        let done = self.ask_at(now, &["--since", since, "--until", TO]);
        assert_eq!(done.code, 0, "{}", done.stderr);
        let name = page::both_forms(&done.stdout, FORM.command);
        self.ask_at(now, &["--text", &name]).stdout
    }
}

// Catches a run put under the wrong type, a message on several lines counted for each, one outside the stretch counted, a copy of a transcript counted as
// a second run, and rows that do not add up to their line or to the whole.
// Asserts REPORT_TO_GM_READS_ALONE.no_line_asked_about, REPORT_TO_GM_READS_ALONE.text_form_for_models.
#[test]
fn each_run_goes_to_its_type_and_all_adds_up() {
    let w = World::new("usage-report");
    let t = NOW + 600;
    let one = |path: &str, head: String, id: &str, out: u64| {
        w.transcript(path, &[head, message(t, id, OPUS, out)]);
    };
    // the first builder's message stands on three lines, and it worked before the stretch and after it
    let own = [
        brief_at(t, "standalone", "S7,S9"),
        message(NOW - 1, "before", OPUS, 9000),
        message(t, "m1", OPUS, 100),
        message(t + 1, "m1", OPUS, 300),
        message(t + 2, "m1", OPUS, 300),
        message(t + 9000, "after", OPUS, 9000),
    ];
    w.transcript("-karo--worktrees-b2/b1.jsonl", &own);
    // the copy that a renamed folder left
    w.transcript("-diagram--worktrees-b2/b1.jsonl", &own[..3]);
    let brief = |feature: &str, task: &str| brief_at(t, feature, task);
    one(
        "-karo--worktrees-b3/b2.jsonl",
        brief("537-x", "T4"),
        "2",
        100,
    );
    one(
        "-karo--worktrees-b3/b3.jsonl",
        brief("standalone", "S8"),
        "3",
        100,
    );
    one(
        "-karo--worktrees-b3/b4.jsonl",
        brief("standalone", "r12"),
        "4",
        50,
    );
    let light = brief("537", "T3").replace("/t/b2", "/t/light4");
    one("-karo--worktrees-light4/b5.jsonl", light, "5", 50);
    let agent = |name: &str| json!({"type": "agent-setting", "agentSetting": name}).to_string();
    one("-karo--worktrees-b3/b6.jsonl", agent("builder"), "6", 50);
    one("-karo/s1.jsonl", agent("pace-look"), "7", 30);
    one("-karo/s2.jsonl", said(t, "hello"), "8", 20);
    let sub = "-karo--worktrees-b2/b1/subagents/agent-a";
    one(&format!("{sub}.jsonl"), said(t, "x"), "9", 100);
    w.put(
        &format!(".claude/projects/{sub}.meta.json"),
        "{\"agentType\": \"plan-review\"}",
    );
    let close = said(t, "CLOSE-OUT 494 T86 X");
    one("-karo/s2/subagents/agent-c.jsonl", close, "10", 10);
    let main = message(t, "11", OPUS, 170).replace("sdk-cli", "cli");
    w.transcript("-karo/co.jsonl", &[main]);
    let other = message(t, "12", "claude-new-9", 20);
    w.transcript("-home-eli-x/o.jsonl", &[other]);
    let reading = |t: u64, percent: u64| {
        json!({"utc": utc(t), "read": utc(t), "percent": percent, "resets": "2026-12-23T07:00:00Z", "account": {"name": "E"}}).to_string()
    };
    let read = [(NOW - 60, 40), (NOW + 3600, 43), (NOW + 7000, 47)].map(|(t, p)| reading(t, p));
    put(&w.0.join(".git").join(LOG), &(read.join("\n") + "\n"));
    // 1000 tokens written in all
    let want = "2.0 h 7.0 None None keys 0.0 None

builders |65.0|4.6|6
- Lane: the lane|30.0|2.1|1
- type not found: None|15.0|1.1|2
- Rule text: None|10.0|0.7|1
- documents: None|5.0|0.4|1
- repair: None|5.0|0.3|1
main |17.0|1.2|1
- : None|17.0|1.2|1
group First|10.0|0.7|1
- plan-review: reads plans|10.0|0.7|1
group Last|6.0|0.4|3
- pace-look: None|3.0|0.2|1
- started as no agent: none|2.0|0.1|1
- close-out: closes|1.0|0.1|1
outside |2.0|0.1|1
- : None|2.0|0.1|1
output 100.0
new 0.0
reread 0.0
written 0.0
claude-opus-5-5 98.0
claude-new-9 2.0
1";
    assert_eq!(w.report(LATER, FROM).trim_end(), want);
}

// Catches points shared out that leave out what a key paid for, so that every type reads low, and all of them lost to one launch not found.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_points_shared_out_hold_those_a_key_paid_for() {
    let w = World::new("usage-report-key");
    let work = message(NOW + 60, "1", OPUS, 100);
    w.transcript("-karo--worktrees-b3/b.jsonl", &[work]);
    let reading = |t: u64, percent: u64| json!({"utc": utc(t), "read": utc(t), "percent": percent, "resets": utc(NOW + 86_400), "account": {"name": "Eli"}});
    let mut log = days([0, 0, 0]);
    log.extend([reading(NOW + 7000, 34), paid(0, 30, &["a start"])]);
    let log: Vec<String> = log.iter().map(Value::to_string).collect();
    put(&w.0.join(".git").join(LOG), &log.join("\n"));
    let got = w.report(LATER, FROM);
    assert!(got.starts_with("2.0 h 7.0 None None keys 3.0 no"), "{got}");
    assert!(got.contains("unknown: a start\n"), "{got}");
    assert!(got.contains("|100.0|7.0|1"), "{got}");
}

// Catches a stretch older than the transcripts told as nothing used, one that begins before them told as whole, points unknown told as none, a short
// question left out, and an hour not all seen or a builder on a key passed over.
// Asserts REPORT_TO_GM_READS_ALONE.nothing_reads_wrong.
#[test]
fn what_is_not_known_is_said_and_never_told_as_zero() {
    let w = World::new("usage-report-old");
    let none = w.ask_at(LATER, &["--since", FROM, "--until", TO]);
    assert!(none.stderr.contains("no transcript written since"));
    let work = message(NOW + 3700, "1", OPUS, 100);
    w.transcript("-karo--worktrees-b3/b.jsonl", &[work]);
    // ten days after the stretch's first hour, whose transcripts may be gone
    let day = 86_400;
    let clipped = w.report(NOW + 3600 + 10 * day, FROM);
    assert!(clipped.starts_with("1.0 h None the usage log holds no reading"));
    let asked = format!(" {NOW}.0 keys 0.0 None\n");
    assert!(clipped.contains(&asked), "{clipped}");
    let gone = w.ask_at(NOW + 11 * day, &["--since", FROM, "--until", TO]);
    let why = "from before 2026-12-20T14:00:00Z, and the stretch ends at 2026-12-19T16:00:00Z";
    assert!(gone.code == 1 && gone.stderr.contains(why));
    let folder = json!({"/gone": {utc(NOW): "", utc(NOW + 7200): "", utc(NOW - 3600): ""}});
    let at = w.0.join(".git").join(folders::FOLDERS);
    put(&at, &folder.to_string());
    let starts = [NOW - 5 * 3600, NOW - 3600, NOW + 60].map(|t| format!("{} k b1\n", utc(t)));
    w.put(".config/l7r/key-starts.log", &starts.concat());
    let two = json!({"utc": utc(NOW + 60), "models": {OPUS: {"output": 100}}});
    let at = w.0.join(".git").join(karo_lane_facts::short_reads::FILE);
    put(&at, &format!("{two}\n"));
    let all = w.report(LATER, FROM);
    let seen = format!("\nunseen {}\n\nbuilders", utc(NOW));
    assert!(all.contains(&seen), "{all}");
    let lost = "keys 0.0 no transcript is found of a builder started on an API key";
    assert!(all.contains(lost), "{all}");
    assert!(all.contains("- short question: asks|50.0|None|1"), "{all}");
}

// Catches a misspelt name let by, an agent that the words lack, a group with no title, and words that do not read; and a report lost to them.
// Asserts REPORT_TO_GM_READS_ALONE.reworded_without_build.
#[test]
fn the_check_names_what_is_wrong_with_the_files() {
    let w = World::new("usage-report-check");
    let check = || w.ask_at(LATER, &["--check"]);
    w.put(".claude/agents/builder.md", "");
    w.put(".claude/agents/plan-review.md", "");
    w.put(".claude/agents/notes.txt", "");
    // by the command itself
    let root = w.0.path().display().to_string();
    let sound = cli(
        &["--root".to_owned(), root, "--check".to_owned()],
        LATER,
        w.0.path(),
    );
    assert_eq!(sound.code, 0, "{}", sound.stderr);
    w.put(".claude/agents/a-new-one.md", "");
    w.words("{{ linse }}", &GROUPS.replace("title = \"First\"", ""));
    let red = check().stderr;
    for part in ["`a-new-one`", "has no `title`", FORM.page, FORM.text] {
        assert!(red.contains(part), "{red}");
    }
    w.words(PLAIN, "[");
    assert!(check().stderr.contains(WORDS.at));
    let work = message(NOW + 60, "1", OPUS, 100);
    w.transcript("-karo--worktrees-b3/b.jsonl", &[work]);
    let done = w.ask_at(LATER, &["--since", FROM, "--until", TO]);
    assert!(done.stdout.contains("usage-report.toml does not read"));
    // with no group at all the agents still stand
    assert!(w.report(LATER, FROM).contains("group Agents|100.0"));
}
