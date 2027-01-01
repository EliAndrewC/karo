// `make decide` and `make plan-delta`: the review a section owes, asked for, and the record slimmed.
// PROCESS: FILE_LINE_CAP.over_bar_refused

use super::*;

pub(super) fn decide(
    words: &[String],
    root: &Path,
    out_root: &Path,
    env: defer::Env<'_>,
) -> crate::Reply {
    let verb = words[0].as_str();
    let dir = resolve(&words[1], root);
    let plan = dir
        .as_ref()
        .and_then(|d| once::read(&d.join("plan.md")))
        .unwrap_or_default();
    // A bundle, `T=a,b,c`, is judged by its first task's section, which every member must share.
    let members = bundle_members(&words[2]);
    let lead = members.first().cloned().unwrap_or_default();
    // A task whose procedure replaces the plan review owes no section and no `make decide`: its close-out is named, nothing is written, and
    // the run passes.
    if let Some(dir) = dir.as_ref().filter(|_| verb == "decide") {
        if let Some(done) = procedure_reply(dir, out_root, &lead, &words[1]) {
            return done;
        }
    }
    let mut sections = dir
        .as_ref()
        .map_or_else(BTreeMap::new, |d| once::sections(d).as_ref().clone());
    let missing = members.iter().find(|t| !sections.contains_key(*t)).cloned();
    let section = sections.remove(&lead).filter(|_| missing.is_none());
    let (Some(dir), Some(section)) = (dir, section) else {
        let named = missing.unwrap_or_else(|| words[2].clone());
        return fail(format!("{verb}: no plan section names {named} in feature {} - put the task's decisions under a heading that names it; a ticked task's repair writes a section of its own, `### {named} repair r<m> (<why>)`, never in the archived one\n", words[1]), 2);
    };
    if let Some(why) = bundle_refusal(&members, &section, &sections, &words[1]) {
        return fail(format!("{verb}: refused - {why}\n"), 2);
    }
    if verb == "section-sha" {
        return said(digest(section.as_bytes()) + "\n");
    }
    // asked before the lint, which asks more of a section without the line
    // PROCESS: PLAN_REVIEWED_BEFORE_TICK.small_change_unreviewed
    let says = checklist::says_small_change(&section);
    let held = |t: &String| status::small_blocked(&dir, t, &section);
    if let Some(why) = members.iter().filter(|_| says).find_map(held) {
        return fail(format!("{verb}: refused - {why}, and the hand-in will refuse it - mend it, take the `**Small change.**` line out and run make decide again for the review it owes\n"), 2);
    }
    let top = karo_records::features::lookup::place_of(&dir).0;
    let shown = members.join(", ");
    let of = (members.as_slice(), lead.as_str(), shown.as_str());
    let (taken, cited) = match linted((&dir, &top, &plan), of, &section, env) {
        Ok(passed) => passed,
        Err(refused) => return refused,
    };
    // PROCESS: `PLAN_LINTED_BEFORE_REVIEW.escape_kept`
    if let Some(reason) = &taken {
        for t in &members {
            defer::record(&top, &dir, t, reason);
        }
    }
    let unasked = checklist::said(&section, &shown);
    let read = super::read_by_another::told(&top, &dir, &lead);
    let at = (dir.as_path(), out_root, top.as_path());
    let (settled, rules) = match rules_of(at, &members, &lead, &section, unasked.as_ref()) {
        Ok(owed) => owed,
        Err(done) => return done,
    };
    let (prompt, stands) = match prompt_of(
        (&dir, out_root),
        &members,
        (&lead, &shown, &section),
        (unasked.as_ref(), &read),
        &rules,
    ) {
        Ok(asked) => asked,
        Err(done) => return done,
    };
    told_reply(
        prompt,
        (&dir, &top),
        &members,
        (&section, &settled, &cited),
        !(stands || unasked.is_some()),
    )
}

// The lint and the approach gate of `section`: the reason its form is put off for, where one is given, and what its cited rules still ask;
// or the refusal.
fn linted(
    (dir, top, plan): (&Path, &Path, &str),
    (members, lead, shown): (&[String], &str, &str),
    section: &str,
    env: defer::Env<'_>,
) -> Result<(Option<String>, String), crate::Reply> {
    // Every finding and the approach gate's refusal go in one report, so that one round of edits can answer them all.
    // PROCESS: `PLAN_LINTED_BEFORE_REVIEW.before_review`
    karo_os::steps::at("decide:lint");
    let small = small::held(top, section);
    let mut found = lint::decide_findings(dir, section, members);
    // PROCESS: `PLAN_LINTED_BEFORE_REVIEW.small_change_unlabeled`
    if small.is_some() {
        found.retain(|f| !f.label());
    }
    let taken = match defer::taken(env, "decide") {
        Err(thin) => return Err(fail(thin, 2)),
        Ok(taken) => taken,
    };
    if taken.is_some() {
        found.retain(|f| !f.deferral());
    }
    let mut checklist = checklist_of((dir, top, plan), members, lead, section, small.is_some());
    // PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.cited_rules_asked
    karo_os::steps::at("decide:cited");
    let cited = cited_rules::unanswered(top, dir, lead);
    let cited = cited.map_or_else(String::new, |q| format!("decide: {q}\n"));
    karo_os::steps::at("decide:checklist");
    checklist.extend(checklist::refusal(top, dir, section, shown));
    let why = lint::decide_refusal(
        dir,
        plan,
        section,
        &found,
        (!checklist.is_empty()).then(|| checklist.join("; ")),
    );
    if !why.is_empty() {
        karo_os::steps::at("decide:size");
        // the size first, since it is why the rest is asked
        let size = small::not_small(top, section);
        let told = size
            .is_none()
            .then(|| size_told(top, section))
            .unwrap_or_default();
        let size = size.map_or_else(String::new, |s| format!("{lead}: {s}. "));
        return Err(fail(
            format!("decide: refused - {size}{why}\n{told}{cited}"),
            2,
        ));
    }
    Ok((taken, cited))
}

// The reply of a `decide` of a task whose procedure replaces the plan review; none where the section's own review is owed.
fn procedure_reply(dir: &Path, out_root: &Path, lead: &str, feature: &str) -> Option<crate::Reply> {
    let name = procedure::replacing_in(dir).tasks.get(lead)?.clone();
    let own = once::sections(dir).get(lead).cloned().unwrap_or_default();
    let changed = checklist::changed(&procedure::root_of(dir));
    if rule_unjudged(dir, lead, Some(&own), &changed).is_some() {
        let top = procedure::root_of(dir);
        if let Some(why) = questions::change_refusal(&top, dir, lead, None) {
            return Some(fail(format!("decide: refused - {why}\n"), 2));
        }
        match rule_first::alone::mended::settle(dir, lead, &own) {
            Err(why) => return Some(fail(format!("decide: refused - {why}\n"), 2)),
            Ok(Some(done)) => return Some(said(done)),
            Ok(None) => {}
        }
        let asked = rule_first::alone::prompt(dir, out_root, lead, &own);
        return Some(asked.map_or_else(
            |why| fail(why + "\n", 1),
            |text| said(format!("{DISPATCHED}\n{text}\n")),
        ));
    }
    Some(said(format!("decide: {lead} runs procedure {name}, which replaces the plan review - no plan section and no make decide; its close-out (docs/process/procedures/{name}.md) is the session's; no command records one now (S3515), so then make tick F={} T={lead} PLAN_REVIEW_OK=\"<what the close-out found>\"\n", feature)))
}

// What the approach gate and the questions refuse of the section's members and of each task built inside it.
fn checklist_of(
    (dir, top, plan): (&Path, &Path, &str),
    members: &[String],
    lead: &str,
    section: &str,
    small: bool,
) -> Vec<String> {
    // PROCESS: TASK_APPROACH_ANSWERED.answered_before_tick
    // PROCESS: TASK_APPROACH_ANSWERED.beside_its_task
    karo_os::steps::at("decide:approach");
    let mut checklist: Vec<String> = members
        .iter()
        .filter_map(|t| approach::refusal_of(dir, top, t, None, !small))
        .collect();
    // each task the section says was built inside it, asked here so that the review reads a section already whole
    // PROCESS: TASK_APPROACH_ANSWERED.where_section_owed
    checklist.extend(
        inside::named(section)
            .iter()
            .filter(|(_, t, _)| !members.contains(t))
            .filter_map(|(_, t, _)| approach::refusal_of(dir, top, t, Some(lead), !small)),
    );
    checklist.extend(approach::apart(plan, members));
    // the questions due before the work, of each member and of each task built inside the section
    // PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.answers_checked
    // PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none
    // PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.aims_answered_unreviewed
    karo_os::steps::at("decide:questions");
    let ask = if !small {
        questions::refusal
    } else {
        questions::aims_refusal
    };
    let ask = |t: &str, host: Option<&str>| {
        let why = ask(dir, t, host, false)?;
        // a refusal over a speed-up's sum is counted, for the figure STOPPED of `make speed-aims`
        speed_aims::note_stop(top, dir, t, host, &why);
        Some(why)
    };
    checklist.extend(members.iter().filter_map(|t| ask(t, None)));
    checklist.extend(
        inside::named(section)
            .iter()
            .filter(|(_, t, _)| !members.contains(t))
            .filter_map(|(_, t, _)| ask(t, Some(lead))),
    );
    // its process rule and the questions on a process change (`questions/answers/change.rs`)
    karo_os::steps::at("decide:change");
    let change = |t: &str, host: Option<&str>| questions::change_refusal(top, dir, t, host);
    checklist.extend(members.iter().filter_map(|t| change(t, None)));
    let within = inside::named(section);
    let within = within.iter().filter(|(_, t, _)| !members.contains(t));
    checklist.extend(within.filter_map(|(_, t, _)| change(t, Some(lead))));
    checklist
}

// The rule review of each judged task: what its settled answers say, and the prompts of those still owed; the reply where it ends
// the run.
fn rules_of(
    (dir, out_root, top): (&Path, &Path, &Path),
    members: &[String],
    lead: &str,
    section: &str,
    unasked: Option<&String>,
) -> Result<(String, Vec<String>), crate::Reply> {
    karo_os::steps::at("decide:rule");
    let changed = checklist::changed(top);
    let rule_owed = |t: &&String| rule_unjudged(dir, t, Some(section), &changed).is_some();
    // and the rule of each task built inside the section, whose answers stand in it, but not of one closed so already
    let boxes = once::text(&dir.join("tasks.md"));
    let closed = |t: &str| {
        lint::task_line::line_of(&boxes, t).is_some_and(|l| inside::built_inside_box(l).is_some())
    };
    let within = inside::named(section).into_iter().map(|(_, t, _)| t);
    let within = within.filter(|t| !members.contains(t) && !closed(t));
    let judged: Vec<String> = members.iter().cloned().chain(within).collect();
    let mut settled = String::new();
    for task in judged.iter().filter(rule_owed) {
        match rule_first::alone::mended::settle(dir, task, section) {
            Err(why) => return Err(fail(format!("decide: refused - {why}\n"), 2)),
            Ok(done) => settled += &done.unwrap_or_default(),
        }
    }
    // a plan review sent before the rule had an agent of its own may still be settled by its answers
    if unasked.is_none() {
        match rule_first::alone::mended::settle_plan(dir, lead, section) {
            Err(why) => return Err(fail(format!("decide: refused - {why}\n"), 2)),
            Ok(Some(done)) => return Err(said(done)),
            Ok(None) => {}
        }
    }
    let rules = judged.iter().filter(rule_owed);
    let rules = rules.map(|t| rule_first::alone::prompt(dir, out_root, t, section));
    let rules: Vec<String> = match rules.collect() {
        Err(why) => return Err(fail(why + "\n", 1)),
        Ok(all) => all,
    };
    Ok((settled, rules))
}

// The prompts of the plan review and the rules', whether the verdict on the section stands, as the third value says.
fn prompt_of(
    (dir, out_root): (&Path, &Path),
    members: &[String],
    (lead, shown, section): (&str, &str, &str),
    (unasked, read): (Option<&String>, &str),
    rules: &[String],
) -> Result<(Result<String, String>, bool), crate::Reply> {
    karo_os::steps::at("decide:bundle");
    let mut stands = false;
    let mut dispatched = false;
    let prompt = if let Some(words) = unasked {
        Ok(if rules.is_empty() {
            words.clone() + read
        } else {
            read.trim_start().to_owned()
        })
    } else if status::review_stands(dir, members, section) {
        // PROCESS: `PLAN_REVIEWED_BEFORE_TICK.blocks_judged`
        stands = true;
        Ok(if let Some(why) = second::owed(dir, lead, Some(section)) {
            let asked = second::prompts(dir, out_root, lead, (true, ""));
            match asked {
                Err(why) => return Err(fail(why + "\n", 1)),
                Ok(asked) if asked.is_empty() => format!("decide: {why}"),
                Ok(asked) => {
                    dispatched = true;
                    asked
                }
            }
        } else {
            format!("decide: the CLEAR verdict on {shown}'s section stands - no block of it is owed another review, so no bundle is built and nothing is to be dispatched (a repair of an ejected change rewrites its section first, which owes the review again)")
        })
    } else if members.len() > 1 {
        dispatched = true;
        second::prompts(dir, out_root, lead, (false, &format!(" BUNDLE (451 T141): this one section is the plan of {shown}; judge every task in it - each of its items for each task where they differ, a finding naming the task it is about - and record its one verdict once, under {lead}: the record writes it under every task the section names.")))
    } else {
        dispatched = true;
        second::prompts(dir, out_root, lead, (false, ""))
    };
    let prompt = prompt.map(|plan| {
        if !dispatched && rules.is_empty() {
            return plan;
        }
        let all: String = rules.iter().map(|r| format!("{r}\n")).collect();
        format!("{DISPATCHED}\n{all}{plan}").trim_end().to_owned()
    });
    Ok((prompt, stands))
}

// The reply of the dispatches, or of why they cannot be made.
fn told_reply(
    prompt: Result<String, String>,
    (dir, top): (&Path, &Path),
    members: &[String],
    (section, settled, cited): (&str, &str, &str),
    kept: bool,
) -> crate::Reply {
    match prompt {
        Ok(text) => {
            let kept = if kept { KEPT } else { "" };
            karo_os::steps::at("decide:told");
            let owed = rule::hand_in_owes(&once::text(&dir.join("tasks.md")), &members);
            let tried: String = members
                .iter()
                .map(|t| questions::change_note(top, dir, t))
                .collect();
            let also = size_told(top, section) + &delta_told(dir, section);
            reply(
                text + "\n",
                settled.to_owned() + &tried + &also + cited + &owed + kept,
                0,
            )
        }
        Err(why) => fail(why + "\n", 1),
    }
}

// What opens the dispatches of `make decide`.
const DISPATCHED: &str = "decide: dispatch each prompt below, whole, to the agent its AGENT line names (`subagent_type`; `model` only where the line has MODEL), all in one message, in the background. The hand-in asks for the verdict of each. Edit nothing they judge until all have ended.";

// What `make decide` says of the size of a builder's work, which settles whether it is reviewed; "" elsewhere and where nothing is changed.
fn size_told(top: &Path, section: &str) -> String {
    let size = checklist::builders(top)
        .then(|| small::size_note(top, checklist::says_small_change(section)));
    let size = size.filter(|s| !s.is_empty());
    size.map_or_else(String::new, |s| format!("decide: {s}\n"))
}

// `make plan-delta`'s answer beside the review of `section`, so that nobody runs it to be told that nothing more is owed (S2304).
fn delta_told(dir: &Path, section: &str) -> String {
    let history = History::new(&dir.join("plan.md"), "HEAD");
    let own: Vec<_> = sections::section_blocks(section).collect();
    let mut keys = status::delta_keys(dir, &history);
    keys.retain(|k| own.iter().all(|(o, ..)| o != k));
    if keys.is_empty() {
        return "decide: no other block of the plan is owed a review, so make plan-delta would add nothing: do not run it\n".to_owned();
    }
    format!("decide: beside this section {} block(s) are owed a review, which make plan-delta dispatches: {}\n", keys.len(), keys.join("; "))
}

// What `make decide` says of the verdict it asks for: which later edits void it. The verdict is recorded against the section's digest and
// kept only across a typo or a change that decides nothing ([`sections::typo_only`], `status::task_current`), so a builder who is not told
// this edits the section after its CLEAR, or while its review runs, and owes another round or has its record refused.
const KEPT: &str = "decide: the verdict will stand for THIS text of the section. It is kept across whitespace, re-wrapping, case, punctuation and up to 3 words respelled, none holding a digit, and across a leftover unfilled `make task-add` stub, or an unfilled line of one, removed; any other edit of the section VOIDS it and owes another round. An edit while the review runs gets its record refused. So write it all first - each figure and its label, item 9's result, each `Filed as T<n>` - dispatch once, and leave the section alone.\n";

// What is said of the tasks of the plan `text` whose blocks among the owed `keys` their answers have settled, "" for none. A section nobody
// has written is asked for no mend.
fn settled_in(dir: &Path, text: &str, keys: &[String]) -> Result<String, String> {
    let mut out = String::new();
    let blank = status::unwritten(text);
    for (task, section) in task_sections(text) {
        if !blank.contains(&task)
            && sections::section_blocks(&section).any(|(k, ..)| keys.contains(&k))
        {
            let done = rule_first::alone::mended::settle_plan(dir, &task, &section)?;
            out += &done.unwrap_or_default();
        }
    }
    // a review of the plan's own blocks alone is no task's
    let plans = rule_first::alone::mended::of_the_plan(text);
    if keys.iter().any(|k| plans.contains_key(k)) {
        let plan = rule_first::alone::mended::PLAN;
        let done = rule_first::alone::mended::settle_plan(dir, plan, "")?;
        out += &done.unwrap_or_default();
    }
    Ok(out)
}

// What opens the plan lint's refusal, by which the spec cycle knows one its drafter can mend.
pub const LINT_REFUSED: &str = "plan-delta: refused, no bundle written";

pub(super) fn plan_delta(dir: &Path, out_root: &Path, env: defer::Env<'_>) -> crate::Reply {
    let plan = dir.join("plan.md");
    let text = once::text(&plan);
    // PROCESS: TASK_APPROACH_ANSWERED.stamp_not_ahead
    let own = status::decided_here(dir);
    let decides = |t: &str| own.as_ref().is_none_or(|own| own.contains(t));
    if let Some(ahead) = approach::future_refusal(&text, None, &decides) {
        return fail(format!("plan-delta: {ahead}\n"), 1);
    }
    let history = History::new(&plan, "HEAD");
    let keys = status::delta_keys(dir, &history);
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    if keys.is_empty() {
        return said(format!(
            "plan-delta: no block of {name}'s plan is owed a review\n"
        ));
    }
    match settled_in(dir, &text, &keys) {
        Err(why) => return fail(format!("plan-delta: refused - {why}\n"), 1),
        Ok(done) if !done.is_empty() => return said(done),
        Ok(_) => {}
    }
    let bodies: Vec<(String, usize)> = blocks(&text)
        .into_iter()
        .filter(|(k, ..)| keys.contains(k))
        .map(|(_, b, at)| (b, at))
        .collect();
    let taken = match defer::taken(env, "plan-delta") {
        Err(thin) => return fail(thin, 2),
        Ok(taken) => taken,
    };
    let top = &karo_records::features::lookup::place_of(dir).0;
    // A section decided under DEFER_FORM_OK keeps it when its block changes; the guard log is read only for a block that asks, since it is
    // read whole.
    let decided = std::cell::OnceCell::new();
    let used = std::cell::Cell::new(false);
    let excused = |task: &str| {
        used.set(taken.is_some());
        taken.is_some()
            || (!task.is_empty()
                && decided
                    .get_or_init(|| defer::decided_under(dir))
                    .contains(task))
    };
    // PROCESS: `PLAN_LINTED_BEFORE_REVIEW.before_review`
    let why = lint::plan_refusal(dir, &text, &bodies, &excused, &decides);
    if !why.is_empty() {
        return fail(format!("{LINT_REFUSED} - {why}\n"), 1);
    }
    // PROCESS: `PLAN_LINTED_BEFORE_REVIEW.escape_kept`
    if let (Some(reason), true) = (&taken, used.get()) {
        defer::record(top, dir, "plan-delta", reason);
    }
    match bundle::delta_prompt(dir, out_root, &keys) {
        Ok(prompt) => reply(prompt + "\n", String::new(), 0),
        Err(why) => fail(why + "\n", 1),
    }
}

pub(super) fn slim(dir: &Path) -> crate::Reply {
    let Some(was) = review_record::value(dir) else {
        return said("");
    };
    let before = review_record::text(dir).unwrap_or_default();
    if let Err(why) = review_record::store(dir, &was, &record::slim_record(&was)) {
        return fail(format!("slim: {why}\n"), 1);
    }
    let slimmed = review_record::text(dir).unwrap_or_default();
    said(format!(
        "slim: {}'s plan review {} KB -> {} KB, its verdicts kept\n",
        dir.file_name().unwrap_or_default().to_string_lossy(),
        before.len() / 1024,
        slimmed.len() / 1024
    ))
}
