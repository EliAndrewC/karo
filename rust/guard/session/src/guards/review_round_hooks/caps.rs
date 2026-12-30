// The round caps of a spec review and a plan review, past which the round arbiter rules.
// Cut from its parent for the 1,000-line bar.
// PROCESS: FILE_LINE_CAP.over_bar_refused

use super::*;

pub(super) fn spec_cap_prefix(feature: &str, pass_no: u64) -> String {
    format!("round:spec-fidelity|{feature}#{pass_no}@")
}

// Why a spec review's round waits for the round arbiter, or "". Each `continue` ruled on this pass lifts its cap by one round.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped
pub(super) fn spec_cap_refusal(root: &Path, feature: &str, round_no: u64, pass_no: u64) -> String {
    if round_no <= SPEC_ROUND_CAP {
        return String::new();
    }
    let prefix = spec_cap_prefix(feature, pass_no);
    let lifted: u64 = checks::arbiter::continues(root, &prefix, 0);
    if round_no - SPEC_ROUND_CAP <= lifted {
        return String::new();
    }
    let trigger = format!("{prefix}{round_no}");
    let refusal = arbiter_trip(
        root,
        &trigger,
        &format!("spec-fidelity|{feature}"),
        &format!("round {round_no} of feature {feature}'s spec review"),
    );
    format!("BLOCKED: round {round_no} of feature {feature}'s spec review - past the five-round cap the round arbiter rules, not the GM. Nothing was dispatched and no round was counted.\n{refusal}")
}

// The feature directory and the tasks that a dispatch's prompt names, where one of the trees here holds the feature. The round is
// then theirs, whatever the active task is: a coordinating session dispatches builders' reviews, while the active task follows
// its own `.tooling/feature.json`. A section dispatch names one task; a block review's names those whose blocks it holds.
pub(super) fn named_subject(
    root: &Path,
    here: Option<&Path>,
    prompt: &str,
) -> Option<(PathBuf, Vec<String>)> {
    let (feature, tasks) = if let Some(c) = SECTION.captures(prompt).ok()? {
        (c[1].to_owned(), vec![c[2].to_owned()])
    } else {
        let c = DELTA.captures(prompt).ok()??;
        (
            c[1].to_owned(),
            c[2].split('-').map(str::to_owned).collect(),
        )
    };
    // A repair section stands uncommitted in its builder's tree, and read from any other tree its first review would be counted
    // among its task's settled rounds. So the tree that the review's bundle was built from comes first, since a subagent
    // builder's `cwd` is the coordinator's tree; then the dispatching tree, then the clone.
    let built = checks::planhold::dispatched_tree(prompt);
    let dir = [built.as_deref(), here, Some(root)]
        .into_iter()
        .flatten()
        .map(|t| karo_records::features::spec_dir::dir(t, &feature))
        .find(|d| d.is_dir())?;
    Some((dir, tasks))
}

// The work tree a dispatch comes from: the nearest directory at or above its `cwd` that holds a `.git`, or none. The session's
// clone will not do for it, since that resolves to the coordinator's tree, whose plan lacks a builder's uncommitted sections.
pub(super) fn dispatching_tree(input: &Value) -> Option<PathBuf> {
    let real = std::fs::canonicalize(field(input, "cwd")).ok()?;
    real.ancestors()
        .find(|d| d.join(".git").exists())
        .map(Path::to_path_buf)
}

// Why the next plan round of a task that the dispatch names, else of the active task, waits for the round arbiter, or "": that of
// the first task past its cap.
pub(super) fn plan_cap_refusal(
    root: &Path,
    here: Option<&Path>,
    prompt: &str,
    ctx: &Ctx,
) -> String {
    let (dir, tasks) = named_subject(root, here, prompt).unwrap_or_else(|| {
        let (dir, task) = active_task(root, ctx);
        (dir, vec![task])
    });
    // The file is large, so it is read once a dispatch, not once a task, and only where a task is named.
    let named: Vec<&String> = tasks.iter().filter(|t| !t.is_empty()).collect();
    if named.is_empty() {
        return String::new();
    }
    let doc = block_reviews(&review_record::path(&dir));
    let alone = prompt.contains(review_record::ALONE_ASKED);
    named
        .into_iter()
        .map(|t| plan_cap_held(root, &dir, &rounds_of(&dir, t, doc.as_ref(), alone)))
        .find(|held| !held.is_empty())
        .unwrap_or_default()
}

// The active feature's directory and task as the plan gate names them: the task empty where it names none, and both where its
// answer cannot be used.
pub(super) fn active_task(root: &Path, ctx: &Ctx) -> (PathBuf, String) {
    // The gate answers `[dir, task]`. A failed run, unreadable JSON or a null in the pair names no task, and an empty task holds
    // nothing either.
    let said = ask_gate_of(
        root,
        &ctx.tree,
        &["plan", "door", "active-task", &root.to_string_lossy()],
        "",
    );
    let pair: Value = if said.code == 0 {
        serde_json::from_str(&said.out).unwrap_or(Value::Null)
    } else {
        Value::Null
    };
    let (Some(dir), Some(task)) = (pair[0].as_str(), pair[1].as_str()) else {
        return (PathBuf::new(), String::new());
    };
    (PathBuf::from(dir), task.to_owned())
}

// The next round of a task's review: its subject as the round's trigger names it, which review it is of, its number, how far past
// its cap that is, and whether its last round judged a text that an earlier one had judged before the text changed.
pub(super) struct Round {
    subject: String,
    of: String,
    number: u64,
    // how many rounds past what is allowed it is: 0 where it is within
    over: u64,
    back: bool,
}

// The next round of `task` in the feature directory `d`, its review file read as `doc`: that of its plan review, or, with `alone`, of the
// review that judges its process rule and nothing else. The two are counted apart, each under a trigger of its own.
pub(super) fn rounds_of(d: &Path, task: &str, doc: Option<&Value>, alone: bool) -> Round {
    if alone {
        let had = doc.map_or(0, |doc| review_record::alone_rounds(doc, task).len());
        let number = u64::try_from(had).unwrap_or(0) + 1;
        return Round {
            subject: format!("{task}{}", review_record::RULE_SUBJECT),
            of: format!("the review of {task}'s process rule"),
            number,
            over: number.saturating_sub(RULE_ROUND_CAP),
            back: false,
        };
    }
    let repair = count::repair_of(d, task);
    let number = rounds_in(doc, task, repair.as_deref()) + 1;
    let open = count::open_rounds(doc, task, repair.as_deref()) + 1;
    Round {
        subject: checks::arbiter::plan_subject(task, repair.as_deref()),
        of: format!("{task}'s plan review"),
        number,
        over: number
            .saturating_sub(PLAN_ROUND_CAP)
            .max(open.saturating_sub(OPEN_ROUND_CAP)),
        back: text_back(doc, task, repair.as_deref()),
    }
}

// Why `round` of a task of the feature directory `d` waits for the round arbiter, or "".
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped
pub(super) fn plan_cap_held(root: &Path, d: &Path, round: &Round) -> String {
    let (round_no, of) = (round.number, &round.of);
    if round.over == 0 && !round.back {
        return String::new();
    }
    let name = d
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    // The trigger names what was counted, so that a ruling on the task's rounds, or on an earlier repair's, lifts no later repair's cap.
    let unit = format!("spec-fidelity|plan:{name}#{}", round.subject);
    let prefix = format!("round:{unit}@");
    let lifted: u64 = checks::arbiter::continues(root, &prefix, 0);
    if !round.back && round.over <= lifted {
        return String::new();
    }
    let trigger = format!("{prefix}{round_no}");
    // A round that the arbiter has already ruled on owes no ruling. Held as owed it could never be cleared, since the arbiter's
    // own dispatch is refused as already ruled.
    if checks::arbiter::ruled(root, &trigger) {
        return String::new();
    }
    let back = if round.back {
        ", its text back to one an earlier round judged"
    } else {
        ""
    };
    let what = format!("round {round_no} of {of}{back}");
    let refusal = arbiter_trip(root, &trigger, &unit, &what);
    // The rule itself is the refusal's next line, so this one names the round alone.
    format!("BLOCKED: {what}. Nothing was dispatched.\n{refusal}")
}
