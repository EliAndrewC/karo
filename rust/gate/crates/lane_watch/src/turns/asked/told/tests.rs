// How a task is told: its times and names, a list held to the record, and a page held to its own totals.

use super::{message, names, page, times};
use std::fmt::Write as _;

// S2457 as the page of `make ttt` has it, its first steps: what one turn did stands in a group, its parts under it.
const RECORD: &str = "<h2>4 min 20 s: S2457 (3 crates changed; 443 lines of code)</h2>
<p>What it took:</p>
<ul>
<li>7 turns of the model: 5 of the task's builders, told below, and 2 of the reviewers they started</li>
</ul>
<p>What happened, in order:</p>
<ul>
<li><b>18.0 s: reading the task and the code</b> (1 turn)</li>
<li><b>7.0 s: writing down the plan, then running the project's checks</b> (1 turn)</li>
<ul>
<li>5.0 s: writing down the plan</li>
<li>2.0 s: running the project's checks</li>
<ul>
<li>1.0 s: reading &quot;x&quot; &lt;y&gt; &amp; z (<span class=\"cut\"><code>a.py</code><span class=\"all\">cat a.py
What happened, in order:
</span></span>)</li>
</ul>
</ul>
<li><b>27.0 s: compiling and running 470 tests</b> (1 turn, 1 compile)</li>
<li><b>1 min 7 s: profiling to find what is slow</b> (1 turn)</li>
<li><b>2 min 21 s: waiting for a run started earlier to end: more of the change; stopped: a fault</b> (1 turn)</li>
</ul>
<p>Steps that ran alone and could run beside others:</p>
<ul>
<li>27.0 s: compiling and running 470 tests</li>
</ul>
";

const WHOLE: &str = "**S2457 (the tests), 4m 20s, 443 lines of code**
- **18s: reading the task and the code**
- **5s: writing down the plan**
- **2s: running the project's checks**
- **27s: compiling and running 470 tests**
  - 18s: compiling
- **1m 7s: profiling to find what is slow**
- **2m 21s: more of the change**
";

fn fault(list: &str) -> Option<String> {
    let record = page(RECORD);
    message(list)[0].fault(Some(&record[0]))
}

// Would catch a form of time that the reports or the GM write read as none, or as two.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_time_is_read_in_each_form_it_is_written() {
    let read = |s: &str| times(s).into_iter().map(|t| t.1).collect::<Vec<_>>();
    assert_eq!(read("28m 55s, 443 lines"), [1735.0]);
    assert_eq!(read("2 h 45 min: the slowest"), [9900.0]);
    assert_eq!(read("5 minutes, 13 seconds"), [313.0]);
    assert_eq!(read("17.6 s: x (29s); then y (1m 2s)"), [17.6, 29.0, 62.0]);
    assert_eq!(read("10s 20s, 470 tests of S2457, 3 more"), [10.0, 20.0]);
}

// Would catch a task known by one of its names and not by the other.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_task_is_named_by_its_number_or_its_rank() {
    assert_eq!(names("the slowest, 532 T48"), ["F532.T48", "slowest"]);
    assert_eq!(names("Largest: F532.T48"), ["F532.T48", "slowest"]);
    assert_eq!(
        names("10th percentile, median, S3075"),
        ["10th percentile", "S3075", "median"]
    );
}

// Would catch a report good or bad in the GM's eyes called the other: steps joined in a bullet, however worded; short steps dropped; totals.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_list_is_held_to_the_steps_of_the_record() {
    assert_eq!(fault(WHOLE), None);
    // the joined bullets of 2026-12-30T07:50:59Z, and the same with no word or time that tells it
    let head = "**S2457, 4m 20s**\n- **18s: reading**\n- **5s: planning**\n- **2s: checks**\n";
    let packed = |b: &str| fault(&format!("{head}{b}- **2m 21s: more of the change**\n")).unwrap();
    let said = "packed, 1 of 5 bullets hold several steps";
    assert_eq!(
        packed("- **1m 34s: ran 470 tests (27s); then a script (1m 7s)**\n"),
        said
    );
    assert_eq!(
        packed("- **1m 34s: ran 470 tests (27s), a script after it (1m 7s)**\n"),
        said
    );
    assert_eq!(packed("- **1m 34s: tests and a script**\n"), said);
    // what stands under a bullet tells its steps apart
    let apart = "- **1m 34s: tests and a script**\n  - 27s: tests\n  - 1m 7s: a script\n";
    assert!(packed(apart).starts_with("steps left out, "));
    // one step of two seconds is one step left out, its time put into its neighbor's or not
    let less = WHOLE.replace("- **2s: running the project's checks**\n", "");
    let gone = "steps left out, 5 of the record's 6 are told";
    assert_eq!(fault(&less).unwrap(), gone);
    assert_eq!(fault(&less.replace("**5s: w", "**7s: w")).unwrap(), gone);
    // one turn's steps in one bullet, those of it under it, as `make ttt` has them
    let group = "- **7s, 1 turn: writing down the plan, then running the project's checks**\n  - 5s: writing";
    assert_eq!(fault(&less.replace("- **5s: writing", group)), None);
    // one time more is a second step's, but for a part told in brackets
    let one = |b: &str| message(&format!("**S1**\n- 1m 31s: check 2{b}\n"))[0].fault(None);
    assert_eq!(one(" (51s compiling, 14 tests)"), None);
    assert_eq!(
        one(", after it 51s of writing").unwrap(),
        "packed, 1 of 1 bullets hold several steps"
    );
    let short = WHOLE.replace("- **5s: writing down the plan**\n", "");
    let short = short.replace("- **2s: running the project's checks**\n", "");
    assert_eq!(
        fault(&short).unwrap(),
        "steps left out, 4 of the record's 6 are told"
    );
    let long = WHOLE.replace("2m 21s", "4m 21s");
    assert_eq!(
        fault(&long).unwrap(),
        "not the report's own, its steps come to 380 s where the record has 260"
    );
    let cut = WHOLE.replace("2m 21s", "1m 21s");
    assert_eq!(
        fault(&cut).unwrap(),
        "steps left out, its steps come to 200 s where the record has 260"
    );
    let totals = "### Largest: F532.T48\n**This took 2h 46m.**\n- 1h 12m: waiting\n- 30m: checks\n- 24m: writing\n- 3m: rest\n";
    assert_eq!(fault(totals).unwrap(), "totals in place of steps");
}

// Would catch the bullets the GM called the form he meant read as packed, for a run of edits that the record splits by a command between.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_form_the_gm_means_holds_one_step_a_bullet() {
    let list = "### 10th percentile: S2954, 6m 40s, no code
- **21s: reading the task and code**
- **4m 3s: its own commands**
  - 2m 1s: a script checking past runs
  - 1m 2s: four smaller analysis scripts
- **1m 46s: writing the change and its write-up**
- **6s: checks** (no code changed, so no tests)
- **10s: finishing the write-up**
- **14s: handing in**
- **2s: final report**

**What stands out:** nothing.
- 5s: not a step
";
    let told = message(list);
    assert_eq!((told.len(), told[0].steps.len()), (1, 9));
    assert_eq!(told[0].fault(None), None);
    let steps = [
        (21, "reading"),
        (243, "commands"),
        (46, "writing"),
        (10, "commands"),
        (50, "writing"),
        (6, "checks"),
        (10, "writing it up"),
        (14, "handing in"),
        (2, "report"),
    ];
    let steps: String = steps.iter().fold(String::new(), |mut folded, (s, w)| {
        let _ = writeln!(folded, "<li><b>{s} s: {w}</b></li>");
        folded
    });
    let record = page(&format!("<h2>6 min 42 s: S2954</h2>\n<ul>\n{steps}</ul>\n"));
    let said = told[0].fault(Some(&record[0])).unwrap();
    assert!(said.starts_with("steps left out, "), "{said}");
}

// Would catch a step whose whole text stands on two lines of the page, as one of the page of 2027-01-01T08:00Z to 14:00Z, read as two steps in one.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_cut_step_is_one_however_many_lines_its_text_has() {
    let step = "<li><b>1 min 9 s: <span class=\"cut\" tabindex=\"0\">first version, then...<span class=\"all\">1 min 9 s: first version, then\nchecking the form (1 turn)</span></span></b> (1 turn)</li>";
    let html = format!("<h2>1 min 9 s: S1</h2>\n<ul>\n{step}\n</ul>\n");
    let told = page(&html);
    assert_eq!(told[0].steps.len(), 1);
    assert_eq!(told[0].page_fault(), None);
}
