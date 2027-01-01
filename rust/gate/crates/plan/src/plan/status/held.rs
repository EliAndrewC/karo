// What a plan and its record hold a feature for: what a judgment reads, the blocks judged as far as its scope, and the answer.

use super::*;

// [`base`] of `spec_dir`'s whole plan, review record and plan-done.md, each read through [`super::once`]: the tick's and plan-delta's one
// read. `delta`, plan-delta's read, takes a missing or unparsed record as `{}`, as `make plan-delta` bundles a first review where a tick is
// held for it.
pub(super) fn read_base(spec_dir: &Path, delta: bool) -> Base {
    let plan = super::super::once::plan_bytes(spec_dir);
    let mut review = reviewed(spec_dir).as_ref().clone();
    // the standalone tasks have no plan stage, so a record not begun owes each task its own review and never a whole plan's
    let unbegun = review.is_none() && karo_records::features::lookup::is_home_dir(spec_dir);
    if (delta || unbegun) && !matches!(review, Some(Ok(_))) {
        review = Some(Ok(Rc::new(json!({}))));
    }
    let done = super::super::once::plan_done(spec_dir);
    base(plan.as_deref(), review, done)
}

// [`judge`], the blocks read only as far as `scope` reaches ([`in_scope`]); None reads every block.
#[cfg(test)]
pub(in crate::plan) fn judge_in(
    plan: Option<&[u8]>,
    review_text: Option<&str>,
    history: Option<&History>,
    done: &str,
    scope: Option<&Scope>,
) -> Option<(&'static str, String)> {
    let read = review_text.map(|r| parsed(r.to_owned()));
    judge_held(plan, read, history, done, scope).map(|(rule, reason, _)| (rule, reason))
}

// (rule, reason, the blocks the judgment listed): every key owed a review under `plan-review-stale`, every BLOCKED key under
// `plan-review-blocked`, each task short of its close-out under `procedure-close-owed`, none where the plan or its record is missing. A
// stale reason shows five keys cut to 60 characters and a BLOCKED one names none; these are all of them, whole, for the record of an
// honored escape.
pub(in crate::plan) type Held = (&'static str, String, Vec<String>);

// What a plan and its record hold a feature for, with the blocks listed, read only as far as `scope` reaches.
pub(in crate::plan) fn judge_held(
    plan: Option<&[u8]>,
    review: Read,
    history: Option<&History>,
    done: &str,
    scope: Option<&Scope>,
) -> Option<Held> {
    finish(
        &base(plan, review, Rc::new(done.to_owned())),
        history,
        scope,
    )
}

// What a judgment reads before its scope: a plan or record missing (its answer whatever the scope), or the record, the plan's
// text and its archive's, which no task changes. No block is judged here: [`owed_in`] judges those its scope reaches.
pub(in crate::plan) enum Base {
    Missing(Held),
    Judged {
        review: Rc<Value>,
        text: String,
        // the plan's task sections, parsed once for the judgment and its scoped asks
        sections: Rc<BTreeMap<String, String>>,
        // plan-done.md
        done: Rc<String>,
        splits: Splits<'static>,
        // made on the first scoped ask, kept for the rest
        layout: Box<std::cell::OnceCell<Layout>>,
        // set where no review is recorded yet
        unbegun: Option<Unbegun>,
    },
}

// [`Base`] of a plan, its record and plan-done.md.
fn base(plan: Option<&[u8]>, read: Read, done: Rc<String>) -> Base {
    #[cfg(test)]
    JUDGED.with(|n| n.set(n.get() + 1));
    let Some(plan) = plan else {
        return Base::Missing(("plan-missing", format!("no plan.md - the plan stage is owed before its review can be (spec D5); then {HOW}"), Vec::new()));
    };
    let text = String::from_utf8_lossy(plan).into_owned();
    let begun = read.is_some();
    let Ok(mut review) = read.unwrap_or_else(|| Ok(Rc::new(json!({})))) else {
        return Base::Missing((
            "plan-review-missing",
            format!("the plan review's record is not JSON - {HOW}"),
            Vec::new(),
        ));
    };
    let unbegun = Unbegun::of(begun.then_some(&*review), &text, &done);
    if !review.get("blocks").is_some_and(Value::is_object)
        && text_of(&review, "plan_text").is_none()
        && text_of(&review, "plan_sha256") == Some(digest(plan).as_str())
    {
        let verdict = review.get("verdict").cloned().unwrap_or(Value::Null);
        let whole: Map<String, Value> = blocks(&text)
            .into_iter()
            .map(|(k, b, _)| (k, json!({"sha256": block_digest(&b), "verdict": verdict})))
            .collect();
        Rc::make_mut(&mut review)["blocks"] = Value::Object(whole);
    }
    let sections = sections_once(&text);
    let (open, archive) = (Rc::clone(&sections), Rc::clone(&done));
    let splits = Splits::of(move || [Rc::clone(&open), sections_once(&archive)]);
    Base::Judged {
        review,
        text,
        sections,
        done,
        splits,
        layout: Box::default(),
        unbegun,
    }
}

// The tasks whose own headings `done`, the archive's text, holds.
pub(super) fn archived_tasks(done: &str) -> BTreeSet<String> {
    let mut tasks = BTreeSet::new();
    for (key, ..) in blocks_once(done).iter() {
        tasks.extend(
            leading_tasks(&heading_text(key))
                .into_iter()
                .map(str::to_owned),
        );
    }
    tasks
}

// A judgment's answer from its [`Base`], the blocks read only as far as `scope` reaches. A plan with no review recorded is held, but where
// every task the scope decides owes none and nothing else in the scope is owed: `make plan-delta` builds no bundle there, so a hold would
// have only its escape to end it.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.tick_held`
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.push_held`
pub(super) fn finish(
    base: &Base,
    history: Option<&History>,
    scope: Option<&Scope>,
) -> Option<Held> {
    let held = judged_on(base, history, scope);
    match base {
        Base::Judged {
            unbegun: Some(first),
            ..
        } if held.is_some() || !scope.is_some_and(|s| first.asks_none(s)) => Some(first.held()),
        _ => held,
    }
}

// [`finish`]'s answer from the blocks and the record alone.
fn judged_on(base: &Base, history: Option<&History>, scope: Option<&Scope>) -> Option<Held> {
    let (review, text) = match base {
        Base::Missing(held) => return Some(held.clone()),
        Base::Judged { review, text, .. } => (review, text.as_str()),
    };
    // an unwritten section is owed by no judgment but its own task's, so it is judged here, by the scope, and not in the shared base
    let kept = scope.map_or_else(BTreeSet::new, |s| s.tasks.clone());
    let (owed_keys, blocked) = owed_in(base, history, scope, &kept);
    // A TASK WHOSE PROCEDURE REPLACES THE PLAN REVIEW is judged on its close-out record alone ([`owed_in`] owes none of its own blocks): a
    // scoped task, unwithdrawn, with no close-out row is held for it
    if let Some(scope) = scope {
        let open: Vec<(&String, &String)> = scope
            .procedures
            .tasks
            .iter()
            .filter(|(t, _)| scope.tasks.contains(*t) && !scope.withdrawn.contains(*t))
            .filter(|(t, _)| !super::super::procedure::closed(review, t))
            .collect();
        if let Some((task, name)) = open.first() {
            let mut reason = super::super::procedure::owed_reason(&scope.procedures, task, name);
            if open.len() > 1 {
                let rest: Vec<&str> = open[1..].iter().map(|(t, _)| t.as_str()).collect();
                reason.push_str("; and so do ");
                reason.push_str(&rest.join(", "));
            }
            let keys = open.iter().map(|(t, _)| (*t).clone()).collect();
            return Some(("procedure-close-owed", reason, keys));
        }
    }
    if !owed_keys.is_empty() {
        return Some((
            "plan-review-stale",
            stale_reason(&owed_keys, text),
            owed_keys,
        ));
    }
    let whole_not_clear = !matches!(review.get("verdict"), None | Some(Value::Null))
        && text_of(review, "verdict") != Some("CLEAR")
        && !review.get("blocks").is_some_and(Value::is_object);
    if !blocked.is_empty() || whole_not_clear {
        let rows = review
            .get("decisions")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let narrowing: Vec<String> = rows
            .iter()
            .filter(|d| text_of(d, "ruling") == Some("NOT LEGITIMATE"))
            .map(|d| text_of(d, "id").unwrap_or("?").to_owned())
            .collect();
        let named = if narrowing.is_empty() {
            "no ruling named".to_owned()
        } else {
            narrowing.join(", ")
        };
        return Some(("plan-review-blocked", format!("the plan review is BLOCKED ({named} ruled NOT LEGITIMATE) - withdraw or overrule the decision in its section, then {HOW}"), blocked));
    }
    None
}

// The keys a judged [`Base`] owes and holds BLOCKED, read only as far as `scope` reaches ([`in_scope`]; None, every block), an unwritten
// section's dropped but `kept`'s tasks' ([`written_only`]): the one reading of what is owed that a tick, a push and `make plan-delta`
// share. A [`Base::Missing`] owes no key: its answer is the base's own.
pub(super) fn owed_in(
    base: &Base,
    history: Option<&History>,
    scope: Option<&Scope>,
    kept: &BTreeSet<String>,
) -> (Vec<String>, Vec<String>) {
    let mut keys = (Vec::new(), Vec::new());
    if let Base::Judged {
        review,
        text,
        sections,
        done,
        splits,
        layout,
        ..
    } = base
    {
        let layout = layout.get_or_init(|| Layout::of(review, text, sections, done));
        let judged = std::cell::RefCell::new(BTreeMap::new());
        // the task's section carries its own current verdict
        let ruled = |t: &str| {
            let current = || section_current(review, text, t, &sections[t], history, splits);
            *judged
                .borrow_mut()
                .entry(t.to_owned())
                .or_insert_with(current)
        };
        // the scope is asked before a block is judged: whether a removed one was a stub, which may read git, waits for the few it reaches
        let wanted = |k: &str| scope.is_none_or(|s| in_scope(k, review, layout, s, &|_, _| false));
        keys = block_status_of(text, layout, &ruled, history, done, splits, &wanted);
        if let Some(scope) = scope {
            // was the removed block a block of the task's unfilled stub (`template::stub_block`, the test `make task-withdraw` removes a
            // section by)? Its earlier text unread - no kept text, no history at its digest - it is not known to be one, and is owed
            let stub_of = |gone: &str, t: &str| {
                let was = layout.have.get(gone);
                let was = was.and_then(|e| earlier_text(e, gone, history));
                was.is_some_and(|text| super::super::template::stub_block(t, &text))
            };
            let reached = |k: &String| in_scope(k, review, layout, scope, &stub_of);
            keys.0.retain(reached);
            keys.1.retain(reached);
            // a task whose procedure replaces the plan review owes none of its own blocks, whatever verdict they carry: its close-out
            // record stands for the review
            if !scope.procedures.tasks.is_empty() {
                let theirs = |k: &String| !procedure_block(k, layout, &scope.procedures.tasks);
                keys.0.retain(theirs);
                keys.1.retain(theirs);
            }
        }
        keys = (
            written_only(keys.0, text, kept),
            written_only(keys.1, text, kept),
        );
    }
    keys
}

// What a judgment held on `owed` says: the blocks changed since their review, which `make plan-delta` bundles, and apart from them the
// blocks of a section still the unfilled stub, which it never bundles - those are its own task's to write, or to close built inside another
// task's section. Named together, a stub would be called "changed" and its builder sent to a plan-delta that owes nothing.
fn stale_reason(owed: &[String], text: &str) -> String {
    let blank = unwritten(text);
    let stub_of = |k: &String| match leading_tasks(&heading_text(k))[..] {
        [t] if blank.contains(t) => Some(t.to_owned()),
        _ => None,
    };
    let (stubs, changed): (Vec<&String>, Vec<&String>) =
        owed.iter().partition(|k| stub_of(k).is_some());
    let listed = |keys: &[&String]| {
        let shown: Vec<String> = keys
            .iter()
            .take(5)
            .map(|k| k.chars().take(60).collect())
            .collect();
        let more = keys
            .len()
            .checked_sub(5)
            .filter(|n| *n > 0)
            .map_or_else(String::new, |n| format!(" and {n} more"));
        format!("{}{more}", shown.join(", "))
    };
    let mut said = Vec::new();
    if !changed.is_empty() {
        said.push(format!("{} block(s) of plan.md changed since their review by more than a typo (feature 375 FR-043): {} - `make plan-delta F=<n>` builds the review of those blocks alone", changed.len(), listed(&changed)));
    }
    if !stubs.is_empty() {
        let tasks: BTreeSet<String> = stubs.iter().filter_map(|k| stub_of(k)).collect();
        let names: Vec<String> = tasks.iter().map(|t| format!("{t}'s")).collect();
        let (is, stub) = if tasks.len() == 1 {
            ("section is", "stub")
        } else {
            ("sections are", "stubs")
        };
        said.push(format!("{} {is} the unfilled `make task-add` {stub} ({}), which `make plan-delta` never bundles (451 T462): write it, then `make plan-delta F=<n>`; or, built inside another task's section, write `Built here: <task> - <what>` there", names.join(" and "), listed(&stubs)));
    }
    said.join("; and ")
}

// What this feature owes, read from its directory.
pub(in crate::plan) fn owed(spec_dir: &Path) -> Option<(&'static str, String)> {
    let plan_path = spec_dir.join("plan.md");
    let plan = super::super::once::plan_bytes(spec_dir);
    let done = karo_records::features::archive::plan_done(spec_dir);
    let read = base(
        plan.as_deref(),
        reviewed(spec_dir).as_ref().clone(),
        Rc::new(done),
    );
    let held = finish(&read, Some(&History::new(&plan_path, "HEAD")), None);
    held.map(|(rule, reason, _)| (rule, reason))
}

// How many whole plans ([`Base`]) read to be judged by this thread, for the tests.
#[cfg(test)]
pub(in crate::plan) fn judged() -> usize {
    JUDGED.with(std::cell::Cell::get)
}

// How many blocks of a plan this thread has judged, for the tests.
#[cfg(test)]
pub(in crate::plan) fn blocks_judged() -> usize {
    BLOCKS.with(std::cell::Cell::get)
}

#[cfg(test)]
thread_local! {
    static JUDGED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    // PROCESS: NONE
    pub(super) static BLOCKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
