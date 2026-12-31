// A question of our lists that let too much through, reworded or added by the daily helper in place of a task (`make question-reword`). A
// builder's task for it cost 0.92 to 1.92 dollars for some 6 to 21 lines (12 tasks of 2026-12-30, S3201), and the helper has read the case.
//
// WHEN: at a question's second miss where one of them is a correction of the GM's, else at its third, so that bugs alone do not keep the
// lists changing. A question that no list asks yet, `new-<words>`, is added by the same count. One reworded twice that misses again is
// reworded no more: words do not hold it, and the day's page says so.
//
// The helper hands in the question's new text, and `text.rs` tries it: only light edits pass, and the page stays under the bar of every
// page. It is a draft on the question's rows, `was` and `now`, and no page is touched yet.
//
// The day's close (`day.rs`) writes all the drafts to their pages with one short history entry, and `make file-staged` files them in one
// commit. What `HEAD` then holds says what became of them, never the command's exit. An edit that came in is `sent` as `reworded:<utc>` or
// `added:<utc>`; those that did not are taken off their pages, and each question's misses file a task, as those of one left with no
// draft do. An open task that a light edit does is withdrawn; one the helper answered a row with (`full`) is a builder's, and is left.
// PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_base::state::field;
use karo_hooks::protocol::Reply;
use karo_lane::missed::{self, is_new, BUG, LISTS};
use karo_lane::owed_due::stamp;
use karo_os::tool;
use karo_records::features::archive::history_parts;
use karo_records::features::{spec_dir, task_view};
use karo_text::builder_pool;
use karo_text::names::STANDALONE;
use karo_text::py_text::is_standalone;
use serde_json::{json, Value};

use super::super::owed::{dir, no, now, ok, record, rows, write_rows};
use super::{change, file, known_task, send, tail, DAY, KEPT_CHARS};

mod text;

// The bar a page is held within, as `split_doc::BAR` of the gate has it.
// PROCESS: MARKDOWN_SIZE_CAPPED.bar_refused
const BAR: usize = 20_000;
// The misses of one question, since it was last reworded, that call for new words, a correction of the GM's among them.
// PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question
const TWICE: usize = 2;
// The same, of bugs alone.
// PROCESS: GUESS
const OF_BUGS: usize = 3;
// How often a question is reworded before a further miss of it goes to the session.
// PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question
const MOST: usize = 2;
// What `sent` opens with on a row whose question was reworded or added, its time after it.
const REWORDED: &str = "reworded:";
const ADDED: &str = "added:";
// The history that has each day's entry, and the lists' index, which counts a page's questions.
const HISTORY: &str = "docs/process/GM_ESCALATIONS_FILTERED/history.md";
const INDEX: &str = "docs/process/question-lists/CLAUDE.md";

// A question whose misses ask for new words: their places in the record, and the open tasks that would write them.
struct Due {
    list: String,
    q: String,
    at: Vec<usize>,
    tasks: BTreeSet<String>,
}

impl Due {
    fn ids(&self) -> String {
        let ids: Vec<String> = self.at.iter().map(|i| format!("#{}", i + 1)).collect();
        ids.join(", ")
    }

    fn page(&self) -> String {
        format!("{LISTS}/{}.md", self.list)
    }
}

// Whether the misses of `row` went to an open task on the text of a list that no builder holds, so that a light edit can take its place. A
// task that any row of `all` was given as a full one is full for each of its rows, whichever way they came to it.
fn open_task(clone: &Path, all: &[Value], row: &Value) -> bool {
    let sent = field(row, "sent");
    let full =
        |r: &Value| r["full"] == true && ["sent", "task"].iter().any(|k| field(r, k) == sent);
    is_standalone(sent)
        && !all.iter().any(full)
        && builder_pool::holding(&dir(clone), STANDALONE, sent).is_none()
        && spec_dir::matching(clone, STANDALONE).iter().any(|d| {
            let open = task_view::file_of(d, sent).is_some_and(|(_, open)| open);
            let text = task_view::own_text(d, sent);
            open && text.lines().any(|l| l == "type: Rule text")
        })
}

// Whether task `id` was closed as done: one still open, or withdrawn, has reworded nothing.
fn done(clone: &Path, id: &str) -> bool {
    is_standalone(id)
        && spec_dir::matching(clone, STANDALONE).iter().any(|d| {
            let closed = task_view::file_of(d, id).is_some_and(|(_, open)| !open);
            let text = task_view::own_text(d, id);
            closed && !text.lines().any(|l| l.starts_with("withdrawn:"))
        })
}

// How often question `q` of `list` was reworded: its light edits, and the tasks its misses were given to that were done.
fn times(clone: &Path, all: &[Value], list: &str, q: &str) -> usize {
    let of = |r: &&Value| field(r, "list") == list && field(r, "q") == q;
    let sent: BTreeSet<&str> = all.iter().filter(of).map(|r| field(r, "sent")).collect();
    let reworded = |s: &&str| s.starts_with(REWORDED) || done(clone, s);
    sent.into_iter().filter(reworded).count()
}

// Every question of `all` that is due: missed often enough with nothing done of it, or given to an open task that a light edit can replace.
fn due(clone: &Path, all: &[Value]) -> Vec<Due> {
    let mut found: Vec<Due> = Vec::new();
    for (i, row) in all.iter().enumerate() {
        let (list, q, sent) = (field(row, "list"), field(row, "q"), field(row, "sent"));
        let waits = sent.is_empty() && field(row, "state") == "named";
        if list.is_empty() || !(waits || open_task(clone, all, row)) {
            continue;
        }
        let known = found.iter().position(|d| d.list == list && d.q == q);
        let place = known.unwrap_or_else(|| {
            let (list, q) = (list.to_owned(), q.to_owned());
            let (at, tasks) = (Vec::new(), BTreeSet::new());
            found.push(Due { list, q, at, tasks });
            found.len() - 1
        });
        found[place].at.push(i);
        if !waits {
            found[place].tasks.insert(sent.to_owned());
        }
    }
    found.retain(|d| {
        let bugs = d.at.iter().all(|&i| field(&all[i], "from") == BUG);
        let enough = d.at.len() >= if bugs { OF_BUGS } else { TWICE };
        (enough || !d.tasks.is_empty()) && times(clone, all, &d.list, &d.q) < MOST
    });
    found
}

// What the helper is told of question `q` of `list`, just named again; "" where nothing is due.
pub(super) fn owed(clone: &Path, all: &[Value], list: &str, q: &str) -> String {
    if times(clone, all, list, q) >= MOST {
        return format!("; question {q} of {list} was reworded {MOST} times already: leave it, the day's page tells the session");
    }
    let of = |d: &Due| d.list == list && d.q == q;
    let line = |d: Due| {
        format!("; question {q} of {list} is due new words, by {}: make question-reword LIST={list} Q={q} FILE=<its text>", d.ids())
    };
    due(clone, all)
        .into_iter()
        .find(of)
        .map_or_else(String::new, line)
}

// The lines of `make question-misses` on the questions due new words, those with a draft left out, and on the light edits of the last week
// with what the helper took on each of its days.
pub(super) fn listed(clone: &Path, all: &[Value]) -> String {
    let mut out = String::new();
    let bare = |d: &Due| d.at.iter().any(|&i| field(&all[i], "now").is_empty());
    for d in due(clone, all).into_iter().filter(bare) {
        let _ = write!(
            out,
            "\ndue new words: question {} of {}, by {}",
            d.q,
            d.list,
            d.ids()
        );
        if !d.tasks.is_empty() {
            let tasks: Vec<String> = d.tasks.into_iter().collect();
            let _ = write!(out, ", in place of the open {}", tasks.join(", "));
        }
    }
    let edits = edits_since(all, &stamp(now().saturating_sub(7 * DAY)));
    let bugs = edits.values().filter(|bug| **bug).count();
    let _ = write!(
        out,
        "\nlight edits of the last 7 days: {}, {bugs} with a bug among their misses",
        edits.len()
    );
    for day in rows(&days(clone)) {
        let (at, cost) = (field(&day, "utc"), field(&day, "cost"));
        let _ = write!(
            out,
            "\nthe helper of {at}: {cost} dollars for {} rows answered and {} light edits",
            day["answered"], day["edits"]
        );
    }
    out
}

// Each question given new words from `since` on, and whether a bug was among its misses.
fn edits_since(all: &[Value], since: &str) -> BTreeMap<[String; 3], bool> {
    let mut edits = BTreeMap::new();
    for r in all {
        let sent = field(r, "sent");
        let at = sent
            .strip_prefix(REWORDED)
            .or_else(|| sent.strip_prefix(ADDED));
        if at.is_some_and(|at| at >= since) {
            let of = ["list", "q", "sent"].map(|k| field(r, k).to_owned());
            *edits.entry(of).or_default() |= field(r, "from") == BUG;
        }
    }
    edits
}

// What each day's helper took, a row a day.
fn days(clone: &Path) -> PathBuf {
    dir(clone).join("karo-question-days.jsonl")
}

// Keeps what the helper of the day since `since` took, `cost` its dollars at list prices as the lane's runner counted them.
pub(super) fn cost_kept(clone: &Path, since: &str, cost: &str) {
    if cost.is_empty() {
        return;
    }
    let all = rows(&file(clone));
    let hers = |r: &&Value| field(r, "answered") >= since && field(r, "from") != BUG;
    let (answered, edits) = (
        all.iter().filter(hers).count(),
        edits_since(&all, since).len(),
    );
    let mut kept = rows(&days(clone));
    kept.push(json!({"utc": since, "cost": cost, "answered": answered, "edits": edits}));
    // where it cannot be written one figure is lost, and the day stands
    let _ = write_rows(&days(clone), &kept);
}

// The drafts in `all` that no page holds yet: each due question that has one, with its text before and after.
fn drafts(clone: &Path, all: &[Value]) -> Vec<(Due, String, String)> {
    let with = |d: Due| {
        let text = |key: &str| {
            let texts = d.at.iter().map(|&i| field(&all[i], key));
            texts.max_by_key(|t| t.len()).unwrap_or_default().to_owned()
        };
        let (was, new) = (text("was"), text("now"));
        (!new.is_empty()).then_some((d, was, new))
    };
    due(clone, all).into_iter().filter_map(with).collect()
}

fn page_at(clone: &Path, rel: &str) -> String {
    std::fs::read_to_string(clone.join(rel)).unwrap_or_default()
}

// `make question-reword`: the new text of question `q` of `list`, from `from`, kept on its rows until the day is closed.
// PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question
pub(super) fn draft(clone: &Path, list: &str, q: &str, from: &str) -> Reply {
    replied(change(clone, |all| drafted(clone, all, (list, q), from)))
}

// `make question-reword TASK=`: question `q` of `list` is due, and needs more than light words. Its misses are given to task `task`, a
// builder's for good, so that the day's close files no other and no later run takes it. A row an open task has already keeps that one.
// PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question
pub(super) fn full(clone: &Path, list: &str, q: &str, (from, task): (&str, &str)) -> Reply {
    replied(change(clone, |all| {
        if !from.is_empty() {
            return Err(
                "give FILE=<its new text> or TASK=<the task that does more than words>, not both"
                    .to_owned(),
            );
        }
        known_task(clone, task)?;
        let due = due_one(clone, all, list, q)?;
        for &i in &due.at {
            if field(&all[i], "sent").is_empty() {
                all[i]["sent"] = json!(task);
            }
            all[i]["full"] = json!(true);
            undrafted(&mut all[i]);
        }
        Ok(format!("question {q} of {list} is a builder's, for {}: {task} does it, and the day's close files no other", due.ids()))
    }))
}

fn replied(said: Result<String, String>) -> Reply {
    said.map_or_else(|why| no(&format!("make question-reword: {why}")), ok)
}

// Takes the draft off a row whose question got no light edit.
fn undrafted(row: &mut Value) {
    if let Some(row) = row.as_object_mut() {
        row.retain(|key, _| key != "was" && key != "now");
    }
}

// Question `q` of `list` where it is due new words, else why it is not.
fn due_one(clone: &Path, all: &[Value], list: &str, q: &str) -> Result<Due, String> {
    missed::known(clone, list, q)?;
    if times(clone, all, list, q) >= MOST {
        return Err(format!("question {q} of {list} was reworded {MOST} times and missed again, so words do not hold it: leave it, the day's page tells the session"));
    }
    let of = |d: &Due| d.list == list && d.q == q;
    due(clone, all).into_iter().find(of).ok_or_else(|| format!("question {q} of {list} is not due new words: {TWICE} misses are, one of them the GM's, or {OF_BUGS} of bugs alone; make question-misses says which are"))
}

// The new text of question `q` of `list`, from `from`, put on its rows in `all`.
fn drafted(
    clone: &Path,
    all: &mut [Value],
    (list, q): (&str, &str),
    from: &str,
) -> Result<String, String> {
    let due = due_one(clone, all, list, q)?;
    if is_new(q) && list == "aim" {
        return Err(format!("every task answers the Aim list, so one more question there is a rule changed: file it as a task (make task-add), then make question-reword LIST=aim Q={q} TASK=<its id>"));
    }
    let Ok(new) = std::fs::read_to_string(clone.join(from)) else {
        return Err(format!("FILE=\"{from}\" could not be read"));
    };
    let new = new.trim();
    let page = page_at(clone, &due.page());
    let old = text::section(&page, q).unwrap_or_default().to_owned();
    if let Some(why) = text::faulty(&old, new).filter(|_| !is_new(q)) {
        return Err(why);
    }
    // the day's other drafts of this page stand in it by then
    let others = drafts(clone, all);
    let others = others.iter().filter(|(d, ..)| d.list == list && d.q != q);
    let stands = others.fold(page, |text, (d, was, now)| {
        text::laid(&text, &d.q, (was, now)).map_or(text, |(after, ..)| after)
    });
    let after = text::laid(&stands, q, (&old, new))?.0.len();
    if after > BAR && after > stands.len() {
        return Err(format!(
            "{} would hold {after} bytes, over its bar of {BAR}: take {} out of this question",
            due.page(),
            after - BAR
        ));
    }
    for &i in &due.at {
        all[i]["was"] = json!(old);
        all[i]["now"] = json!(new);
    }
    Ok(format!("question {q} of {list} has its new words, for {}; the day's close files them with the day's others", due.ids()))
}

fn git(clone: &Path, args: &[&str]) -> tool::Said {
    tool::ask(clone, "git", args, "")
}

// The words a command left, its errors last, cut for a line of the day's page.
fn left(said: &tool::Said) -> String {
    let all = format!("{}\n{}", said.out, said.err);
    let words: Vec<&str> = all.split_whitespace().collect();
    tail(&words.join(" "), KEPT_CHARS)
}

// Files by their paths, each with its text before and after.
type Files = BTreeMap<String, (String, String)>;

// What a draft became on its page: its question's number and its words as they stand there, or why it is not there.
type Outcome = Result<(String, String), String>;

// The pages with the drafts `drafts` in them, and what became of each draft, in their order.
fn lay(clone: &Path, drafts: &[(Due, String, String)]) -> (Files, Vec<Outcome>) {
    let mut files = Files::new();
    // a page somebody is writing is left alone, or the commit would take their words with it
    let clean = |page: &str| git(clone, &["diff", "--quiet", "HEAD", "--", page]).ok();
    let shared = [HISTORY, INDEX].into_iter().find(|p| !clean(p));
    let mut put = |(d, was, new): &(Due, String, String)| {
        let page = d.page();
        let held = shared.or_else(|| (!clean(&page)).then_some(page.as_str()));
        if let Some(held) = held {
            return Err(format!("{held} held an edit not committed"));
        }
        let (before, stands) = files.get(&page).cloned().unwrap_or_else(|| {
            let text = page_at(clone, &page);
            (text.clone(), text)
        });
        let (after, n, words) = text::laid(&stands, &d.q, (was, new))?;
        files.insert(page, (before, after));
        if is_new(&d.q) {
            counted(clone, &mut files, &d.list, &n);
        }
        Ok((n, words))
    };
    let each = drafts.iter().map(&mut put).collect();
    (files, each)
}

// The lists' index put into `files` with the page `list` said to have the `n` questions it now has, where its line counts them.
fn counted(clone: &Path, files: &mut Files, list: &str, n: &str) {
    let n: usize = n.parse().unwrap_or_default();
    let (_, text) = files.entry(INDEX.to_owned()).or_insert_with(|| {
        let text = page_at(clone, INDEX);
        (text.clone(), text)
    });
    let line = text
        .lines()
        .find(|l| l.starts_with(&format!("- `{list}.md`")));
    let line = line.unwrap_or_default().to_owned();
    let count = |n: usize| format!("{} questions", text::word(n));
    *text = text.replacen(&line, &line.replacen(&count(n - 1), &count(n), 1), 1);
}

// An edit as it is told: its question, its rows, and why the question missed the last of them.
type Edit = (String, String, String);

// The history's entry for the day's edits.
fn entry(edits: &[Edit]) -> String {
    let day = &stamp(now())[..10];
    let names: Vec<&str> = edits.iter().map(|(q, ..)| q.as_str()).collect();
    let mut out = format!("\n## The daily helper gave new words to {} ({day}, S3201, `correction_names_question`)\n\n", names.join(", "));
    for (q, ids, why) in edits {
        let why = why.split_whitespace().collect::<Vec<_>>().join(" ");
        let why: String = why.chars().take(KEPT_CHARS).collect();
        let _ = writeln!(out, "- **Weighed**: a light edit of {q}, after rows {ids} of `make question-misses`. **The cause**: {why}");
    }
    out + "- **Taken**: the words on its page, with no task and no plan review, by the count of its misses.\n- **Reopens**: a later row of `make question-misses` that names one of them.\n"
}

// The day's drafts put into their pages and filed in one commit, and what became of each said in `notes`. The open tasks they replace are
// withdrawn. The record is read again once that is done, since a correction may have joined it meanwhile.
// PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question
fn file_drafts(clone: &Path, notes: &mut Vec<String>) {
    let all = rows(&file(clone));
    let drafts = drafts(clone, &all);
    if drafts.is_empty() {
        return;
    }
    let (files, each) = lay(clone, &drafts);
    let edit = |((d, ..), to): (&(Due, String, String), &Outcome)| {
        let (n, _) = to.as_ref().ok()?;
        let why = d.at.last().map_or("", |&i| field(&all[i], "why"));
        Some((
            format!("question {n} of `{}.md`", d.list),
            d.ids(),
            why.to_owned(),
        ))
    };
    let edits: Vec<Edit> = drafts.iter().zip(&each).filter_map(edit).collect();
    let words: Vec<&str> = each
        .iter()
        .flatten()
        .map(|(_, words)| words.as_str())
        .collect();
    let failed = if edits.is_empty() {
        None
    } else {
        filed(clone, files, &edits, &words).err()
    };
    let (at, mut replaced) = (stamp(now()), BTreeSet::new());
    let kept = change(clone, |all| {
        for ((d, ..), to) in drafts.iter().zip(&each) {
            let name = format!("question {} of {}, for {}", d.q, d.list, d.ids());
            let came = match (to, &failed) {
                (Ok((n, _)), None) => Ok(n),
                (Err(why), _) | (_, Some(why)) => Err(why),
            };
            for &i in &d.at {
                if let Ok(n) = came {
                    let how = if is_new(&d.q) { ADDED } else { REWORDED };
                    all[i]["q"] = json!(n);
                    all[i]["sent"] = json!(format!("{how}{at}"));
                } else {
                    undrafted(&mut all[i]);
                }
            }
            match came {
                Ok(_) => {
                    notes.push(format!("Given new words: {name}."));
                    replaced.extend(d.tasks.iter().cloned());
                }
                Err(why) => notes.push(format!("NOT given new words: {name}: {why}")),
            }
        }
        Ok(())
    });
    if let Err(why) = kept {
        notes.push(format!("These edits: {why}."));
    }
    if !replaced.is_empty() {
        withdraw(clone, &replaced, notes);
    }
}

// The pages `files` and the history's entry for `edits` written and filed in one commit. Where `HEAD` does not hold all of `words` after it,
// each file is put back as it was, and why is said.
fn filed(clone: &Path, mut files: Files, edits: &[Edit], words: &[&str]) -> Result<(), String> {
    let history = page_at(clone, HISTORY);
    let longer = format!("{}\n{}", history.trim_end(), entry(edits));
    files.insert(HISTORY.to_owned(), (history, longer));
    let put =
        |rel: &str, text: &str| karo_os::file_swap::put(&clone.join(rel), text.as_bytes()).is_ok();
    let mut said = "a page could not be written".to_owned();
    if files.iter().all(|(rel, (_, new))| put(rel, new)) {
        let home = HISTORY.trim_end_matches("/history.md");
        // a history that cannot be rolled over is refused by the filing for its size
        let parts = history_parts::write(&clone.join(home)).unwrap_or_default();
        let parts = parts.iter().map(|p| format!("{home}/{p}"));
        let paths: Vec<String> = files.keys().cloned().chain(parts).collect();
        let each: Vec<String> = edits
            .iter()
            .map(|(q, ids, _)| format!("{q} for {ids}"))
            .collect();
        let paths = format!("FILES={}", paths.join(" "));
        let msg = format!(
            "MSG=chore: the daily helper's light edits, by rows of make question-misses - {}",
            each.join("; ")
        );
        said = left(&tool::ask(
            clone,
            "make",
            &["file-staged", &paths, &msg],
            "",
        ));
    }
    let head = |rel: &String| git(clone, &["show", &format!("HEAD:{rel}")]).out;
    let heads: String = files.keys().map(head).collect();
    if words.iter().all(|w| heads.contains(w)) {
        return Ok(());
    }
    for (rel, (was, _)) in &files {
        put(rel, was);
    }
    Err(said)
}

// Withdraws the open tasks `replaced`, which a light edit did, and files that.
fn withdraw(clone: &Path, replaced: &BTreeSet<String>, notes: &mut Vec<String>) {
    let tasks = replaced.iter().cloned().collect::<Vec<_>>().join(" ");
    let (t, msg) = (
        format!("T={tasks}"),
        format!("MSG=withdrawn as done by the daily helper: {tasks}"),
    );
    let why = "WHY=its question was given new words by the daily helper (S3201)";
    for args in [
        &["task-withdraw", "F=standalone", &t, why][..],
        &["file-staged", &msg],
    ] {
        let said = tool::ask(clone, "make", args, "");
        if !said.ok() {
            notes.push(format!(
                "{tasks}, now done, could not be withdrawn: {}",
                left(&said)
            ));
            return;
        }
    }
}

// The day's light edits, for its close: the drafts filed, a task filed for each question due and given no draft that came in, and the
// session told of each that missed since `since` although it was reworded twice. What the day's page says of them.
// PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question
pub(super) fn close(clone: &Path, since: &str) -> Vec<String> {
    let mut notes = Vec::new();
    file_drafts(clone, &mut notes);
    let all = rows(&file(clone));
    for d in due(clone, &all) {
        let bare = d.at.iter().copied();
        let bare: Vec<usize> = bare
            .filter(|&i| field(&all[i], "sent").is_empty())
            .collect();
        if bare.is_empty() {
            continue;
        }
        let name = format!("Question {} of {}", d.q, d.list);
        let task = d.tasks.first().cloned();
        match task.map_or_else(|| send(clone, &d.list, &d.q, &d.ids()), Ok) {
            Ok(task) => {
                let kept = change(clone, |all| {
                    for i in bare {
                        all[i]["sent"] = json!(task);
                    }
                    Ok(())
                });
                let but = kept.map_or_else(|why| format!(", but {why}"), |()| String::new());
                let said = format!("{name} got no new words today: {task} is to write them, for {}{but}", d.ids());
                record("escalation", "answered", &said, "question-unnamed");
                notes.push(said);
            }
            Err(why) => notes.push(format!("{name} got no new words, and its task could not be filed, so the next day tries again: {why}")),
        }
    }
    for (i, row) in all.iter().enumerate() {
        let (list, q) = (field(row, "list"), field(row, "q"));
        let new = field(row, "state") == "named" && field(row, "answered") >= since;
        if new && field(row, "sent").is_empty() && times(clone, &all, list, q) >= MOST {
            notes.push(format!("FOR YOU TO DECIDE: question {q} of {list} was reworded {MOST} times and missed again (#{}). It is reworded no more: a tool, a rule or another place to ask it is owed, by a task.", i + 1));
        }
    }
    notes
}

#[cfg(test)]
mod tests;
