// PROCESS: `LATER_ROUND_READS_DIFF`, `STALE_TERMS_SEARCHED`
//
// `review-round-hooks`: A SPEC-FIDELITY ROUND AFTER THE FIRST READS THE DIFF, AND THE TOOLING SEES TO IT. On a later round of a
// spec review the prompt is rewritten: the round, the previous verdict verbatim, the diff of the feature directory since the last
// dispatch, then the session's own prompt. The dispatch is routed to `spec-fidelity-verify`. A MODE 4 plan review is held only to
// its round cap, and a MODE 1 exception check passes; either sent to the twin goes to `spec-fidelity`.
//
// The old value of something changed is looked for before a round is spent on it; past the round caps the round arbiter rules.
// `REVIEW_ROUND_OK`, `STALE_TERMS_OK` and `ARBITER_OK`, each with a reason, are the escapes. A prompt that names
// `REQUEST_AT=<sha>` (a spec-cycle's starting commit) gets a diff without `request.md` and its parts.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{SystemTime, UNIX_EPOCH};

use fancy_regex::Regex;
use serde_json::{json, Value};

use karo_base::difflib::unified;
use karo_base::escape::{enough, reason};
use karo_base::state::field;
use karo_check_rounds::checks;
use karo_check_rounds::checks::rounds::STALE;
use karo_hooks::protocol::{Answer, Event, Guard, OnPass, Reply};
use karo_os::log::{self, civil};
use karo_os::session::Session;
use karo_os::tool::{ask, ask_gate_of};
use karo_records::features::review_record;
use karo_text::layout;
use karo_text::py_text::lines_kept;

// The guard.
pub const GUARD: Guard = Guard {
    name: "review-round-hooks",
    events: &["PreToolUse"],
    matcher: "Agent",
    decide,
};

// How many rounds one pass of a spec review may take before the round arbiter rules.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped
const SPEC_ROUND_CAP: u64 = 5;
// How many rounds a plan review may take on one task before the round arbiter rules, unless its text comes back first
// ([`count::text_back`]). A round of the arbiter costs two of the reviewer's, and it accepted nearly every plan it was asked about at the
// third (S132). `count::rounds_in` counts them, a task section's own rounds through a CLEAR.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped
const PLAN_ROUND_CAP: u64 = 4;
// How many of them may block in a row: a finding with a harm gets one second look, and one still open after it is the arbiter's. A round
// whose findings named no harm is ended by `make decide`, no round after it (`plan/rule_first/alone/mended.rs`).
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped
const OPEN_ROUND_CAP: u64 = 2;
// The same for the review of a process rule judged alone, whose rounds S132 did not measure.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped
const RULE_ROUND_CAP: u64 = 2;
const ARBITER_TOKEN: &str = "ARBITER_OK";
const STALE_TOKEN: &str = "STALE_TERMS_OK";
const TOKEN: &str = "REVIEW_ROUND_OK";
const AGENT: &str = "spec-fidelity";
// The agent that judges a process rule apart from the plan: its rounds alone are held here.
const RULE_CHECK: &str = review_record::RULE_CHECK;
// The agent that reviews a task's plan section: its rounds are held as the plan's.
const PLAN_REVIEW: &str = review_record::PLAN_REVIEW;
const TWIN: &str = "spec-fidelity-verify";
const VERDICTS: [&str; 3] = ["CHANGES REQUIRED", "FAITHFUL", "NOT-REVIEWABLE"];
const SNAP_SUFFIXES: [&str; 6] = ["md", "json", "txt", "py", "html", "csv"];
// The largest file a snapshot holds: a CONVENTION.
// PROCESS: LATER_ROUND_READS_DIFF.snapshot_base
const SNAP_MAX_BYTES: u64 = 2_000_000;

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

fn hit(pattern: &Regex, text: &str) -> bool {
    pattern.is_match(text).unwrap_or(false)
}

static FEATURE: LazyLock<Regex> = LazyLock::new(|| {
    re(&[
        karo_records::features::spec_dir::PATTERN,
        r"((?:\d{3}|standalone)-[a-z0-9][a-z0-9-]*)",
    ]
    .concat())
});
// The commit at which a spec-cycle froze the request it works from. Words added to the request since are the next amendment's, so
// the round's diff leaves the request out.
// PROCESS: SPEC_AMENDMENT_ONE_CYCLE.request_frozen
static REQUEST_AT: LazyLock<Regex> = LazyLock::new(|| re(r"\bREQUEST_AT=([0-9a-f]{7,40})\b"));
static SPEC_MODE: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\bMODE\s*[23]\b"));
static PLAN_MODE: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\bMODE\s*4\b|\bPLAN REVIEW\b"));
static EXCEPTION_MODE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\bMODE\s*1\b|\bEXCEPTION CHECK\b"));
static MODE_LINE: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^\s*MODE\b[\s:-]*(.*)$"));
static WORD_EXCEPTION: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\bEXCEPTION\b"));
static WORD_PLAN: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\bPLAN\b"));
static REWRITTEN: LazyLock<Regex> = LazyLock::new(|| {
    re(r"^MODE 3 \(VERIFY\) - round \d+ of feature ((?:\d{3}|standalone)-[a-z0-9][a-z0-9-]*)")
});
static STATED: LazyLock<Regex> =
    LazyLock::new(|| re(r"[Vv]erdict\W{0,6}(CHANGES REQUIRED|FAITHFUL|NOT-REVIEWABLE)"));
// The subject that the section dispatch of `make decide` names (`plan::bundle::task_prompt`): "feature <NNN-slug>, task <T>".
static SECTION: LazyLock<Regex> = LazyLock::new(|| {
    re(r"\bfeature ((?:\d{3}|standalone)-[a-z0-9][a-z0-9-]*), task ([ST]\d+[a-z]?)\b")
});
// The subject that the dispatch of `make plan-delta` names (`plan::bundle::delta_prompt`): "of feature <NNN-slug>'s plan", its
// tasks in the name of its bundle's directory, `plan-<NNN-slug>-blocks-<T05-T07>-<8 hex>`.
static DELTA: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"\bof feature ((?:\d{3}|standalone)-[a-z0-9][a-z0-9-]*)'s plan\b(?s:.*?)-blocks-((?:[ST]\d+[a-z]?-)*[ST]\d+[a-z]?)-[0-9a-f]{8}/",
    )
});
static HISTORY: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^## Review history\s*$"));
static NEXT_SECTION: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^## "));

// What this guard needs from outside the call: the tree whose `scripts/gates/karo-gate.sh` it asks.
pub(crate) struct Ctx {
    pub(crate) tree: PathBuf,
}

fn production(tree: PathBuf) -> Ctx {
    Ctx { tree }
}

// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped
fn arbiter_trip(root: &Path, trigger: &str, unit: &str, detail: &str) -> String {
    let _ = checks::arbiter::trip(root, trigger, "round", unit, detail, &Value::Null, "");
    checks::arbiter::refusal(&[trigger.to_owned()], None)
}

// `spec`, `plan` or `exception`, by precedence: a MODE 2 or 3 marker wins, then the dispatch's own MODE line, then the forms of
// the contract's headings.
// PROCESS: LATER_ROUND_READS_DIFF.mode_told_apart
pub(crate) fn classify_mode(prompt: &str) -> &'static str {
    if hit(&SPEC_MODE, prompt) {
        return "spec";
    }
    if let Ok(Some(m)) = MODE_LINE.captures(prompt) {
        let words = m.get(1).map_or("", |g| g.as_str());
        if hit(&WORD_EXCEPTION, words) {
            return "exception";
        }
        if hit(&WORD_PLAN, words) {
            return "plan";
        }
    }
    if hit(&PLAN_MODE, prompt) {
        return "plan";
    }
    if hit(&EXCEPTION_MODE, prompt) {
        return "exception";
    }
    "spec"
}

fn group_of(pattern: &Regex, text: &str) -> Option<String> {
    Some(pattern.captures(text).ok()??.get(1)?.as_str().to_owned())
}

fn feature_of(prompt: &str) -> String {
    group_of(&FEATURE, prompt).unwrap_or_default()
}

// The feature that a review's dispatch prompt REVIEWS: a rewritten round names it first, and a first round's prompt names it as
// its first `specs/` path.
fn reviewed_feature(prompt: &str) -> String {
    group_of(&REWRITTEN, prompt.trim_start()).unwrap_or_else(|| feature_of(prompt))
}

fn preamble(
    feature: &str,
    round_no: u64,
    new_pass: bool,
    verdict_text: &str,
    verdict_from: &str,
    diff: &str,
    frozen: Option<&str>,
) -> String {
    let mut parts = vec![
        format!("MODE 3 (VERIFY) - round {round_no} of feature {feature}, assembled by the tooling at dispatch (rust/guard/session/src/guards/review_round_hooks.rs, feature 249)."),
        String::new(),
        "THE RULE (the GM, 2026-09-14): a round after the first reviews the paragraphs that changed, not the whole spec. Read ONLY this preamble and the passages a grep of the feature directory for the ids and terms it names turns up. Do not read spec.md, request.md or tasks.md end to end. Where the session's prompt below asks a whole-spec question (every FR has an SC, every task id is defined), answer it from the diff and a grep, never from a re-read. Say which passages you read in full.".to_owned(),
    ];
    if new_pass {
        parts.push(String::new());
        parts.push("This is round 1 of a NEW PASS: the previous verdict was FAITHFUL, so the diff below amends an accepted spec and the five-round cap counts from here (the GM's 2026-09-12 ruling).".to_owned());
    }
    if let Some(sha) = frozen {
        parts.push(String::new());
        parts.push(format!("The GM's request is frozen at {sha} for this cycle (REQUEST_AT, 477 T389): request.md and its request/ parts are left out of the diff below, and words added since are the next amendment's - raise no item on them."));
    }
    let head = match verdict_from {
        "transcript" => "=== The previous round's verdict, VERBATIM from the reviewer's own transcript ===",
        "history" => "=== The previous round as the SESSION recorded it in the spec's Review history (the reviewer's own words were not recoverable from the transcripts - judge the items against the request, not against this summary) ===",
        _ => "=== No previous verdict could be recovered - the spec's Review history is empty ===",
    };
    let verdict = if verdict_text.trim().is_empty() {
        "(none)"
    } else {
        verdict_text.trim()
    };
    let body = if diff.trim().is_empty() {
        "Nothing in the feature directory changed since the previous dispatch."
    } else {
        diff.trim()
    };
    parts.extend([String::new(), head.to_owned(), String::new(), verdict.to_owned(), String::new(), format!("=== What changed in feature {feature} since that round was dispatched (unified diff) ==="), String::new(), body.to_owned(), String::new(), "=== The session's prompt follows ===".to_owned(), String::new()]);
    parts.join("\n")
}

fn no_reason(token: &str) -> String {
    format!(
        "BLOCKED: {token} with no reason given.\n\nAn escape is a workaround, and a workaround nobody can audit is indistinguishable from the\nrule not existing. Say why, in the prompt, and it ships with it:\n\n    {token}=\"<why this dispatch needs the whole spec read again>\"\n\nTwo words and eight characters is the whole bar - \"restructured spec\" clears it.\n(GM 2026-08-30, feature 170; the reasons are what `make audit` shows you.)\n"
    )
}

#[must_use]
pub fn stale_refusal(feature: &str, rendered: &str) -> String {
    // The check runs before a round because a later round costs nearly what a first reading does, and what it most often finds is
    // text left saying the old thing. The message leaves that reason out, since its reader has only to act.
    format!(
        "\nBLOCKED: feature {feature} {STALE} of something this change moved.\n{rendered}\n\nNothing was dispatched and no round was counted. Either:\n  - fix the lines above (and anything else the change made untrue), then dispatch again; or\n  - if they are NOT stale, dispatch again with {STALE_TOKEN}=\"<why they stand: 2+ words, 8+ characters>\" in the prompt.\n"
    )
}

// One branch's record and answer.
pub(crate) struct Outcome {
    pub(crate) event: &'static str,
    pub(crate) rule: String,
    pub(crate) detail: String,
    pub(crate) answer: Vec<Answer>,
}

fn outcome(event: &'static str, rule: &str, detail: impl Into<String>) -> Outcome {
    Outcome {
        event,
        rule: rule.to_owned(),
        detail: detail.into(),
        answer: Vec::new(),
    }
}

fn refused(rule: &str, detail: impl Into<String>, text: String) -> Outcome {
    Outcome {
        answer: vec![Answer::Refuse(text)],
        ..outcome("blocked", rule, detail)
    }
}

// What a dispatch of a spec review is counted as, and the verdict it follows.
struct Turn {
    verdict: String,
    // Where `verdict` was found: `transcript`, `history` or nowhere.
    from: &'static str,
    // No reading of the substance stands yet: this dispatch is round 1 as written, and there is nothing to hold it by.
    first: bool,
    new_pass: bool,
    round_no: u64,
    pass_no: u64,
}

// PROCESS: LATER_ROUND_READS_DIFF.pass_restarted
fn turn_of(input: &Value, feature: &str, root: &Path, dirs: (&Path, &Path, &Path)) -> Turn {
    let (feature_dir, state, snap) = dirs;
    let (mut verdict, mut word) = previous_verdict(field(input, "transcript_path"), feature);
    let mut from = if verdict.is_empty() { "" } else { "transcript" };
    if verdict.is_empty() {
        verdict = review_history(&feature_dir.join("spec.md"));
        if !verdict.is_empty() {
            from = "history";
            word = verdict_of(&verdict);
        }
    }
    let pass = read_pass(state);
    let prev_round = read_round(state).max(1);
    let unread = word == "NOT-REVIEWABLE" && prev_round <= 1;
    let new_pass = word == "FAITHFUL"
        || !checks::arbiter::closed(root, &spec_cap_prefix(feature, pass), None).is_empty()
        || closed::since(root, feature, pass, (snap, feature_dir));
    let first = unread || !snap.is_dir();
    let round_no = if new_pass || first {
        1
    } else if word == "NOT-REVIEWABLE" {
        prev_round
    } else {
        prev_round + 1
    };
    Turn {
        verdict,
        from,
        first,
        new_pass,
        round_no,
        pass_no: pass + u64::from(new_pass),
    }
}

// The two holds that a later round meets, rewritten or read whole: the search for old values, then the round cap. What the search
// left, and the log's note of the escapes that opened them; or the refusal.
// PROCESS: STALE_TERMS_SEARCHED.searched_before_sent
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped
fn holds(
    prompt: &str,
    feature: &str,
    root: &Path,
    dirs: (&Path, &Path),
    turn: &Turn,
    ctx: &Ctx,
) -> Result<(stale::Search, String), Box<Outcome>> {
    let search = stale::stale_check(prompt, feature, root, dirs, ctx)?;
    let mut note = search.note();
    let held = spec_cap_refusal(root, feature, turn.round_no, turn.pass_no);
    if !held.is_empty() {
        let why = reason(prompt, ARBITER_TOKEN);
        if !enough(&why) {
            let detail = format!("{feature} round {}", turn.round_no);
            return Err(Box::new(refused("spec-round-cap", detail, held)));
        }
        note = format!("{note} {ARBITER_TOKEN}: {why}");
    }
    Ok((search, note))
}

fn first_chars(text: &str, n: usize) -> String {
    text.chars().take(n).collect()
}

// PROCESS: LATER_ROUND_READS_DIFF.later_round_rewritten
// PROCESS: LATER_ROUND_READS_DIFF.routed_to_verify
fn later_round(
    input: &Value,
    ti: &Value,
    prompt: &str,
    feature: &str,
    root: &Path,
    dirs: (&Path, &Path, &Path),
    ctx: &Ctx,
) -> Outcome {
    let (feature_dir, state, snap) = dirs;
    let turn = turn_of(input, feature, root, dirs);
    if turn.first {
        return Outcome {
            answer: vec![kept(feature_dir, state, 1, None)],
            ..outcome("permitted", "first-reading-after-not-reviewable", feature)
        };
    }
    let (search, note) = match holds(prompt, feature, root, (feature_dir, snap), &turn, ctx) {
        Ok(open) => open,
        Err(held) => return *held,
    };
    let round_no = turn.round_no;
    let frozen = group_of(&REQUEST_AT, prompt);
    let (diff, named) = what_changed(state, feature_dir, frozen.is_some());
    let new_prompt = preamble(
        feature,
        round_no,
        turn.new_pass,
        &turn.verdict,
        turn.from,
        &diff,
        frozen.as_deref(),
    ) + prompt;
    let mut updated = ti.clone();
    updated["prompt"] = json!(new_prompt);
    updated["subagent_type"] = json!(TWIN);
    let context = format!("review-round: this dispatch was rewritten into MODE 3 round {round_no} of feature {feature} and ROUTED to `{TWIN}`: the last verdict and the feature's diff since were prepended, and the reviewer reads those and grep hits alone. For a deliberate full re-read, dispatch again with {TOKEN}=\"<reason: 2+ words, 8+ characters>\" in the prompt.");
    let rule = search.rule(&note);
    let mut answer = vec![Answer::Rewrite(updated), Answer::Notice(context)];
    answer.extend(search.notice(feature));
    answer.push(kept(feature_dir, state, round_no, Some(turn.pass_no)));
    Outcome {
        answer,
        // ESCAPE RECORDED HERE: STALE_TERMS_OK
        ..outcome(
            "rewrote",
            rule,
            format!("{feature} round {round_no}, {named} unheld named{note}"),
        )
    }
}

fn plan_gate_outcome(prompt: &str, root: &Path, here: Option<&Path>, ctx: &Ctx) -> Option<Outcome> {
    let held = plan_cap_refusal(root, here, prompt, ctx);
    if held.is_empty() {
        return None;
    }
    let why = reason(prompt, ARBITER_TOKEN);
    if enough(&why) {
        // ESCAPE RECORDED HERE: ARBITER_OK
        return Some(outcome("escaped", "plan-round-cap", why));
    }
    let first = first_chars(held.lines().next().unwrap_or(""), 200);
    Some(refused("plan-round-cap", first, held))
}

// A FULL READING IS A ROUND LIKE ANY OTHER: the escape opens the rewrite alone. It is counted, and it meets the search and the cap;
// uncounted, a run of full readings would never reach the cap.
// PROCESS: LATER_ROUND_READS_DIFF.full_read_escapes
fn escaped(input: &Value, prompt: &str, feature: &str, root: Option<&Path>, ctx: &Ctx) -> Outcome {
    let mut why = reason(prompt, TOKEN);
    if !enough(&why) {
        return refused(
            &format!("{TOKEN}-no-reason"),
            first_chars(prompt, 200),
            no_reason(TOKEN),
        );
    }
    let mut answer = Vec::new();
    if let Some(root) = root {
        let feature_dir = karo_records::features::spec_dir::dir(root, feature);
        if !feature.is_empty() && feature_dir.is_dir() {
            let state = rounds_home(root).join("review-round").join(feature);
            let snap = state.join("snapshot");
            let turn = turn_of(input, feature, root, (&feature_dir, &state, &snap));
            if !turn.first {
                match holds(prompt, feature, root, (&feature_dir, &snap), &turn, ctx) {
                    Ok((search, note)) => {
                        why += &format!(" [{feature} round {}]{note}", turn.round_no);
                        answer.extend(search.notice(feature));
                    }
                    Err(held) => return *held,
                }
            }
            let pass = turn.new_pass.then_some(turn.pass_no);
            answer.push(kept(&feature_dir, &state, turn.round_no, pass));
        }
    }
    Outcome {
        answer,
        ..outcome("escaped", "review-round-ok", why)
    }
}

// A plan review or an exception check that was sent to the twin, with its agent put right: the twin reads later rounds of a spec
// alone, and answers any other dispatch that it gives no verdict. One sent to `spec-fidelity` is returned as it is.
// PROCESS: LATER_ROUND_READS_DIFF.mode_told_apart
fn to_reader(ti: &Value, mode: &str, found: Outcome) -> Outcome {
    if field(ti, "subagent_type") != TWIN {
        return found;
    }
    let mut updated = ti.clone();
    updated["subagent_type"] = json!(AGENT);
    let kind = if mode == "plan" {
        "a plan review"
    } else {
        "an exception check"
    };
    let context =
        format!("review-round: `{TWIN}` gives no verdict on {kind}, so this dispatch was sent to `{AGENT}`, its prompt unchanged.");
    let (event, rule) = if found.event == "escaped" {
        (found.event, found.rule)
    } else {
        ("rewrote", "wrong-agent".to_owned())
    };
    Outcome {
        event,
        rule,
        detail: format!("{mode} review sent to {AGENT}: {}", found.detail),
        answer: vec![Answer::Rewrite(updated), Answer::Notice(context)],
    }
}

// The whole decision, or None for a call this guard has nothing to say of.
// PROCESS: LATER_ROUND_READS_DIFF.mode_told_apart
// PROCESS: STALE_TERMS_SEARCHED.searched_before_sent
pub(crate) fn verdict(input: &Value, tool: &str, clone: &str, ctx: &Ctx) -> Option<Outcome> {
    let null = Value::Null;
    let ti = input.get("tool_input").unwrap_or(&null);
    if tool != "Agent"
        || ![AGENT, TWIN, PLAN_REVIEW, RULE_CHECK].contains(&field(ti, "subagent_type"))
    {
        return None;
    }
    let prompt = field(ti, "prompt");
    let mode = classify_mode(prompt);
    let root = Some(Path::new(clone)).filter(|_| !clone.is_empty());
    if mode == "plan" {
        if let Some(found) =
            root.and_then(|r| plan_gate_outcome(prompt, r, dispatching_tree(input).as_deref(), ctx))
        {
            // a refusal sends nothing, so it has no agent to put right
            let refused = found.event == "blocked";
            return Some(if refused {
                found
            } else {
                to_reader(ti, mode, found)
            });
        }
    }
    if mode != "spec" {
        let found = outcome(
            "permitted",
            "other-mode",
            format!("{mode} review passes untouched"),
        );
        return Some(to_reader(ti, mode, found));
    }
    let feature = feature_of(prompt);
    if prompt.contains(TOKEN) {
        return Some(escaped(input, prompt, &feature, root, ctx));
    }
    let Some(root) = root.filter(|r| {
        !feature.is_empty() && karo_records::features::spec_dir::dir(r, &feature).is_dir()
    }) else {
        let detail = if feature.is_empty() {
            "no feature named by its number in the prompt".to_owned()
        } else {
            feature
        };
        return Some(outcome("permitted", "no-feature", detail));
    };
    let feature_dir = karo_records::features::spec_dir::dir(root, &feature);
    // The rounds are the feature's, so a linked worktree of the clone keeps them in the common git directory.
    let state = rounds_home(root).join("review-round").join(&feature);
    let snap = state.join("snapshot");
    if !snap.is_dir() {
        let first = kept(&feature_dir, &state, 1, None);
        if has_review_round(&feature_dir.join("spec.md")) {
            let context = format!("review-round: feature {feature} already records a review round, but there is no earlier snapshot to diff against, so this dispatch is not rewritten. Dispatch `{TWIN}`, not `{AGENT}`, with the previous round's items and ONLY the changed passages in the prompt.");
            return Some(Outcome {
                answer: vec![Answer::Notice(context), first],
                ..outcome("reminded", "history-without-snapshot", feature)
            });
        }
        return Some(Outcome {
            answer: vec![first],
            ..outcome("permitted", "first-round", feature)
        });
    }
    Some(later_round(
        input,
        ti,
        prompt,
        &feature,
        root,
        (&feature_dir, &state, &snap),
        ctx,
    ))
}

// The git directory that a feature's rounds are kept in: the common directory that the layout resolver names, which is one for
// every work tree of a checkout. A linked tree's `.git` is a FILE, which the resolver follows and no path can be joined onto. A
// root with no `.git` of its own is not walked up from: its rounds stay under `<root>/.git`.
// PROCESS: LATER_ROUND_READS_DIFF.snapshot_base
fn rounds_home(root: &Path) -> PathBuf {
    root.join(".git")
        .exists()
        .then(|| layout::common_dir(root))
        .flatten()
        .unwrap_or_else(|| root.join(".git"))
}

// This session's clone as the guard resolved it, else the work tree `cwd` stands in.
fn clone_for(event: &Event, session: &Session) -> String {
    if let Some(dir) = session.clone_dir().filter(|d| d.is_dir()) {
        return dir.to_string_lossy().into_owned();
    }
    let given = field(&event.input, "cwd");
    let at = if given.is_empty() { "." } else { given };
    let said = ask(
        Path::new("."),
        "git",
        &["-C", at, "rev-parse", "--show-toplevel"],
        "",
    );
    if said.ok() {
        said.out.trim().to_owned()
    } else {
        String::new()
    }
}

pub(crate) fn answer(event: &Event, session: &Session, clone: &str, ctx: &Ctx) -> Vec<Answer> {
    let Some(found) = verdict(&event.input, event.tool(), clone, ctx) else {
        return Vec::new();
    };
    let detail = found.detail.replace(['\t', '\n'], " ");
    log::fire(
        "review-round",
        found.event,
        &detail,
        &found.rule,
        &event.input,
        session,
    );
    found.answer
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    if event.tool() != "Agent" {
        return Vec::new();
    }
    let here = std::env::current_dir().unwrap_or_default();
    let tree = std::env::var("KARO_GUARD_TREE").map_or(here, karo_base::kept_tree::files);
    answer(
        event,
        session,
        &clone_for(event, session),
        &production(tree),
    )
}

// The guard's entries that are no hook event: `state <clone> <feature>`, `verdict-of <text>`.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    let say = |stdout: String, code: i32| Reply {
        stdout,
        stderr: String::new(),
        code,
    };
    let arg = |i: usize| args.get(i).map_or("", String::as_str);
    match arg(0) {
        "state" => {
            let state = rounds_home(Path::new(arg(1)))
                .join("review-round")
                .join(arg(2));
            let snapshot = if state.join("snapshot").is_dir() {
                "yes"
            } else {
                "no"
            };
            say(
                format!("round={} snapshot={snapshot}", read_round(&state)),
                0,
            )
        }
        "verdict-of" => say(verdict_of(arg(1)), 0),
        other => say(
            format!("review-round-hooks: unknown mode '{other}' (want: state <clone> <feature>)"),
            1,
        ),
    }
}

mod caps;
mod closed;
mod count;
mod snapshot;
mod stale;
mod transcript;
mod unheld;

use caps::{dispatching_tree, plan_cap_refusal, spec_cap_prefix, spec_cap_refusal};
use count::{block_reviews, rounds_in, text_back};
#[cfg(test)]
use count::{plan_rounds, READS};
use snapshot::{kept, read_pass, read_round, walked, what_changed};
use transcript::{has_review_round, previous_verdict, review_history, verdict_of};

#[cfg(test)]
mod closed_tests;
#[cfg(test)]
mod cycle_tests;
#[cfg(test)]
mod frozen_tests;
#[cfg(test)]
mod refused_tests;
#[cfg(test)]
mod ruled_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tree_tests;
#[cfg(test)]
mod unheld_tests;
#[cfg(test)]
mod unsearched_tests;
