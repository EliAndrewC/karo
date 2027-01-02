// PROCESS: CHECK_AGENT_PINS_ITS_TIER.tier_pinned
// PROCESS: CHECK_AGENT_PINS_ITS_TIER.session_tier_named
// Every subagent check runs on the tier recorded for it: a model and an effort, both pinned in its file, which Claude Code reads, and both in
// its row of `.settings/agent-models.json` (`rows.rs`), which says why. The two are written together by `make agent-model` (`set.rs`), a
// setting's change with nothing to compile, and this scan holds them alike.
//
// Judgment runs on Opus. What is purely mechanical is a script and runs on no model. A downgrade stands only after the cheaper model is run
// on artifacts with known findings, ten hard cases first and twenty at most, and misses no more than the card's bars
// allow (`CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial`; the method, and every model tried so far: `docs/process/feature-work/part-2.md`, "Models tried"). The GM may move a check ahead of its trial: its row then says
// that nobody has measured it, and names the task that reads it.
//
// Nothing is inherited. An agent file with no `model:` runs on the session's model and one with no `effort:` at the session's effort, so a
// check's quality and cost would change with whatever the session happens to run on. Both keys are owed by every file but those whose row
// says `session`, and the roster is derived from the directory: a new agent owes its row the day it lands.
//
// An agent file that a project links from a kept build of the tools is theirs: their own scan holds its tier by their own table, so the project
// owes it no row, and one it has is a copy that goes stale with the tools' next move (S3284).
//
// PROCESS: AGENT_OMITS_ROOT_CLAUDE_MD.claude_md_omitted
// A defined agent is not handed the CLAUDE.md files: what a subagent should know belongs in its own specification, and the files cost tens
// of thousands of tokens at every launch. Every file carries `omitClaudeMd: true` but the ones `KEEPS_CLAUDE_MD` names.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use karo_gate_core::record::repo::git_show;
use karo_lane_facts::row_effort;

use super::{files_in, re, read, rel};
use crate::checks::frontmatter;

mod rows;
pub(in crate::checks) mod set;

use rows::{Rows, EFFORTS, FILE, MODELS, SESSION};

pub(super) type Pinned = BTreeMap<String, BTreeMap<String, String>>;

// The agent that a session starts to build. Its row is the session's always: the lane's runner starts it on what the settings
// `builder-model` and `builder-effort` say, and a pinned file would stand over them.
const BUILDER: &str = "builder";

// How a row and its file are changed.
const SET: &str = "make agent-model A=<agent> MODEL=<model> EFFORT=<effort> WHY=\"<why>\"";

// `pinned` without the agents whose row says the session's model and effort, which the tier rules do not hold.
fn tiered(mut pinned: Pinned, rows: &Rows) -> Pinned {
    pinned.retain(|a, _| !rows.get(a).is_some_and(rows::Row::on_session));
    pinned
}

// The agents of `pinned` whose files the tree at `root` links from a kept build of the tools.
fn linked(pinned: &Pinned, root: &Path) -> BTreeSet<String> {
    let theirs = |a: &&String| row_effort::linked(root, a).is_some();
    pinned.keys().filter(theirs).cloned().collect()
}

// Each row for an agent the tools hold the tier of.
fn copied(linked: &BTreeSet<String>, rows: &Rows) -> Vec<String> {
    let copies: Vec<_> = linked.iter().filter(|a| rows.contains_key(*a)).collect();
    if copies.is_empty() {
        return Vec::new();
    }
    vec![format!("rows of {FILE} for agents linked from the tools, whose own table holds them - drop them: {copies:?}")]
}

// Each agent on the session's model and effort by its row whose file pins either, and the builder where its row names any other.
fn session_pinned(pinned: &Pinned, rows: &Rows) -> Vec<String> {
    let mut bad: Vec<String> = rows
        .iter()
        .filter(|(_, row)| row.on_session())
        .filter(|(a, _)| pinned.get(*a).is_some_and(|fm| fm.contains_key("model") || fm.contains_key("effort")))
        .map(|(a, _)| format!("{a}: its row in {FILE} says {SESSION}, so its file pins neither `model:` nor `effort:` - drop the keys, or set the row: {SET}"))
        .collect();
    if rows.get(BUILDER).is_some_and(|row| !row.on_session()) {
        bad.push(format!("{BUILDER}: its row in {FILE} says {SESSION} for both - what a builder starts on is set by make tiers SET=builder-model= and SET=builder-effort="));
    }
    bad
}

// agent -> why it keeps the CLAUDE.md files. An entry here is a measured case that the GM approved, never a session's convenience: the
// session shows what leaving the files out cost that check on recorded findings, and the row says so. It is empty: no check has been found
// to miss anything without them.
const KEEPS_CLAUDE_MD: [(&str, &str); 0] = [];

// Each `*.md` of the agents directory by its stem, and a problem for each that has no frontmatter.
pub(super) fn pinned(agents: &Path) -> (Pinned, Vec<String>) {
    let mut out = Pinned::new();
    let mut bad = Vec::new();
    for p in files_in(agents, ".md") {
        let stem = p
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        match frontmatter(&read(&p)) {
            Some(fm) => {
                out.insert(stem, fm);
            }
            None => bad.push(format!("{stem}.md: no YAML frontmatter - open the file with a `---` block holding name, model, effort and omitClaudeMd")),
        }
    }
    (out, bad)
}

fn found(pinned: &Pinned) -> Vec<String> {
    // PROCESS: CHECK_PROVEN_TO_FIRE.subjects_counted
    if pinned.len() >= 11 {
        return Vec::new();
    }
    vec![format!("only {} agent files found - the roster is derived from .claude/agents/, so the repository root resolved wrong", pinned.len())]
}

fn untiered(pinned: &Pinned, rows: &Rows) -> Vec<String> {
    let files: BTreeSet<&String> = pinned.keys().collect();
    let table: BTreeSet<&String> = rows.keys().collect();
    let mut bad = Vec::new();
    let no_row: Vec<_> = files.difference(&table).collect();
    if !no_row.is_empty() {
        bad.push(format!(
            "agent files with no row in {FILE} - {SET}: {no_row:?}"
        ));
    }
    let no_file: Vec<_> = table.difference(&files).collect();
    if !no_file.is_empty() {
        bad.push(format!(
            "rows of {FILE} for agents that do not exist - drop them: {no_file:?}"
        ));
    }
    bad
}

// Each agent whose `key` is not one of `legal`, with what it says (`<missing>` for none).
fn not_pinned(pinned: &Pinned, key: &str, legal: &[&str]) -> BTreeMap<String, String> {
    pinned
        .iter()
        .filter(|(_, fm)| !fm.get(key).is_some_and(|v| legal.contains(&v.as_str())))
        .map(|(a, fm)| {
            (
                a.clone(),
                fm.get(key).map_or("<missing>", String::as_str).to_owned(),
            )
        })
        .collect()
}

fn inherited_model(pinned: &Pinned) -> Vec<String> {
    let wrong = not_pinned(pinned, "model", &MODELS);
    if wrong.is_empty() {
        return Vec::new();
    }
    vec![format!("a check runs on opus or sonnet, pinned - never inherit, never absent, never fable; {SET}: {wrong:?}")]
}

fn inherited_effort(pinned: &Pinned) -> Vec<String> {
    let wrong = not_pinned(pinned, "effort", &EFFORTS);
    if wrong.is_empty() {
        return Vec::new();
    }
    vec![format!(
        "a check pins its effort ({}) - an absent one is the session's; {SET}: {wrong:?}",
        EFFORTS.join(", ")
    )]
}

fn disagreeing(pinned: &Pinned, rows: &Rows) -> Vec<String> {
    let field = |fm: &BTreeMap<String, String>, k: &str| fm.get(k).cloned().unwrap_or_default();
    rows.iter()
        .filter_map(|(a, row)| pinned.get(a).map(|fm| (a, row, field(fm, "model"), field(fm, "effort"))))
        .filter(|(_, row, m, e)| (m, e) != (&row.model, &row.effort))
        .map(|(a, row, m, e)| format!("{a}: its file says ({m}, {e}), its row in {FILE} ({}, {}) - write both at once: {SET}", row.model, row.effort))
        .collect()
}

fn claude_md(pinned: &Pinned, keeps: &[(&str, &str)]) -> Vec<String> {
    let kept: BTreeSet<&str> = keeps.iter().map(|k| k.0).collect();
    let omits = |a: &str| {
        pinned
            .get(a)
            .and_then(|fm| fm.get("omitClaudeMd"))
            .is_some_and(|v| v == "true")
    };
    let mut bad: Vec<String> = kept
        .iter()
        .filter(|a| !pinned.contains_key(**a) || omits(a))
        .map(|a| format!("KEEPS_CLAUDE_MD names an agent that is gone or that carries the field after all - drop the row: {a}"))
        .collect();
    let wrong: Vec<&String> = pinned
        .keys()
        .filter(|a| !kept.contains(a.as_str()) && !omits(a))
        .collect();
    if !wrong.is_empty() {
        bad.push(format!("a defined agent carries `omitClaudeMd: true` in its frontmatter (feature 256, GM 2026-09-19: what a subagent should know belongs in its own specification, not in CLAUDE.md or the memory index) - missing in: {wrong:?}. Add the field, and write into the contract each project rule the check's job depends on."));
    }
    bad
}

fn malformed(rows: &Rows) -> Vec<String> {
    rows.iter()
        .filter_map(|(a, row)| Some(format!("{FILE}, {a}: {}", row.wrong()?)))
        .collect()
}

// Each agent on another model or effort than in `old` with the old row's reason still: a move that says no why.
// PROCESS: CHECK_AGENT_PINS_ITS_TIER.move_says_why
fn unexplained(old: &Rows, rows: &Rows) -> Vec<String> {
    let moved = |(a, row): (&String, &rows::Row)| {
        let was = old.get(a)?;
        (!row.same_tier(was) && row.why == was.why).then(|| {
            format!("{a}: moved from ({}, {}) to ({}, {}) with the old row's reason - say why it moves: {SET}", was.model, was.effort, row.model, row.effort)
        })
    };
    rows.iter().filter_map(moved).collect()
}

// The rows where the work in `root` began, none where there is no such commit or it held no such file.
fn before(root: &Path) -> Rows {
    let base = karo_os::work_base::merge_base(root);
    let text = git_show(root, &base, FILE).filter(|_| !base.is_empty());
    text.and_then(|t| rows::parsed(&t).ok()).unwrap_or_default()
}

// The settings that would put subagents on the 1-hour prompt cache. It doubles the price of every write a subagent makes in its whole run,
// only to keep a prefix of a few thousand tokens warm; the default 5 minutes covers a fan-out.
fn hour_ttl(paths: &[std::path::PathBuf], root: &Path) -> Vec<String> {
    let hour = re(
        r#"(?i)(?:cacheTtl|CLAUDE_CODE_SUBAGENT_PROMPT_CACHE_TTL)["']?\s*[:=]\s*["']?(?:1h|60m|3600)"#,
    );
    paths
        .iter()
        .filter(|p| hour.is_match(&read(p)).unwrap_or(false))
        .map(|p| format!("{}: a 1-hour subagent cache doubles every write a subagent makes - remove it (feature 383 FR-038)", rel(p, root)))
        .collect()
}

fn ttl_sources(root: &Path) -> Vec<std::path::PathBuf> {
    let mut out: Vec<std::path::PathBuf> = [".claude/settings.json", ".claude/settings.local.json"]
        .iter()
        .map(|p| root.join(p))
        .filter(|p| p.is_file())
        .collect();
    out.extend(files_in(&root.join(".claude/agents"), ".md"));
    out.extend(files_in(&root.join("scripts/container"), ""));
    out.extend(files_in(&root.join("docs/instructions"), ".md"));
    out
}

// The scan: the rows well formed and every move of them explained, every agent file pinned to its row and launched without the CLAUDE.md
// files, and no setting that keeps a subagent's cache for an hour.
pub(in crate::checks) fn scan(root: &Path) -> Vec<String> {
    let (mut all, mut bad) = pinned(&root.join(".claude/agents"));
    bad.extend(found(&all));
    bad.extend(claude_md(&all, &KEEPS_CLAUDE_MD));
    bad.extend(hour_ttl(&ttl_sources(root), root));
    let linked = linked(&all, root);
    all.retain(|a, _| !linked.contains(a));
    let mut rows = match rows::read(root) {
        Ok(rows) => rows,
        Err(why) => {
            bad.push(why);
            return bad;
        }
    };
    bad.extend(malformed(&rows));
    bad.extend(unexplained(&before(root), &rows));
    bad.extend(copied(&linked, &rows));
    rows.retain(|a, _| !linked.contains(a));
    bad.extend(untiered(&all, &rows));
    bad.extend(session_pinned(&all, &rows));
    let held = tiered(all, &rows);
    bad.extend(inherited_model(&held));
    bad.extend(inherited_effort(&held));
    bad.extend(disagreeing(&held, &rows));
    bad
}

#[cfg(test)]
mod tests {
    use super::rows::row;
    use super::*;

    // An agent whose row says the session's: its file pins neither key, and the tier rules pass over it. The builder's row says nothing else.
    // Asserts CHECK_AGENT_PINS_ITS_TIER.session_tier_named.
    #[test]
    fn a_session_tier_agent_pins_neither_key() {
        let mut seeded = Pinned::new();
        seeded.insert(
            "quiz".to_owned(),
            [("model".to_owned(), "opus".to_owned())].into(),
        );
        seeded.insert("x".to_owned(), BTreeMap::new());
        let mut rows: Rows = [("quiz".to_owned(), row(SESSION, SESSION, "judges"))].into();
        assert!(session_pinned(&seeded, &rows)[0].starts_with("quiz: its row in"));
        assert_eq!(tiered(seeded, &rows).keys().collect::<Vec<_>>(), ["x"]);
        rows.insert(BUILDER.to_owned(), row("opus", "high", "builds"));
        assert!(session_pinned(&Pinned::new(), &rows)[0].starts_with("builder: its row in"));
    }

    // Asserts CHECK_AGENT_PINS_ITS_TIER.move_says_why.
    // Would catch an agent moved to a cheaper or dearer model by an edit of the file that gives no reason for it.
    #[test]
    fn a_move_with_the_old_reason_is_refused_and_one_with_its_own_is_not() {
        let fx = karo_gate_core::ci::fixtures::scratch("agent-moves");
        let git = |args: &[&str]| karo_gate_core::ci::fixtures::git(&fx, args);
        let put = |model: &str, why: &str| {
            let rows: Rows = [("a".to_owned(), row(model, "high", why))].into();
            crate::checks::tests::put(&fx, FILE, &rows::written(&rows));
        };
        git(&["init", "-q"]);
        put("opus", "judges");
        git(&["add", "-A"]);
        git(&[
            "-c",
            "user.name=a",
            "-c",
            "user.email=a@b",
            "commit",
            "-qm",
            "a",
        ]);
        assert_eq!(before(&fx), Rows::new());
        git(&["branch", "-f", "develop"]);
        let told = || -> Vec<String> {
            let of_move = |p: &String| p.contains("moved from");
            scan(&fx).into_iter().filter(of_move).collect()
        };
        assert_eq!(told(), Vec::<String>::new());
        put("sonnet", "judges");
        assert!(told()[0].starts_with("a: moved from (opus, high) to (sonnet, high)"));
        put("sonnet", "the trial passed");
        assert_eq!(told(), Vec::<String>::new());
    }

    // Asserts CHECK_AGENT_PINS_ITS_TIER.tier_pinned.
    // Would catch a project asked for a row of an agent the tools hold, one that keeps a copy of their row, and one whose own agent, or one linked
    // from anywhere else, is let by with none.
    #[test]
    fn an_agent_linked_from_the_tools_owes_no_row_and_a_copy_of_theirs_is_refused() {
        let fx = crate::checks::scratch("agent-linked");
        let put = |path: &str, text: &str| crate::checks::tests::put(&fx, path, text);
        let pins = "---\nmodel: opus\neffort: low\nomitClaudeMd: true\n---\n";
        put("tools/good.1/agents/theirs.md", pins);
        put("elsewhere/strange.md", pins);
        put("tree/.claude/agents/own.md", pins);
        let link = |to: &str, name: &str| {
            let at = fx.join("tree/.claude/agents").join(name);
            std::os::unix::fs::symlink(fx.join(to), at).unwrap();
        };
        link("tools/good.1/agents/theirs.md", "theirs.md");
        link("elsewhere/strange.md", "strange.md");
        karo_text::env::set("KARO_TOOLS_DIR", fx.join("tools"));
        let told = |agents: &[&str]| -> Vec<String> {
            let rows: Rows = agents
                .iter()
                .map(|a| ((*a).to_owned(), row("opus", "low", "judges")))
                .collect();
            put(&format!("tree/{FILE}"), &rows::written(&rows));
            let mut bad = scan(&fx.join("tree"));
            bad.retain(|p| !p.contains("agent files found"));
            bad
        };
        assert_eq!(told(&["own", "strange"]), Vec::<String>::new());
        let copy = told(&["own", "strange", "theirs"]);
        assert_eq!(copy.len(), 1, "{copy:?}");
        assert!(copy[0].contains("linked from the tools") && copy[0].ends_with("[\"theirs\"]"));
        let bare = told(&[]);
        assert_eq!(bare.len(), 1, "{bare:?}");
        assert!(bare[0].contains("with no row") && bare[0].ends_with("[\"own\", \"strange\"]"));
    }

    #[test]
    fn a_tree_without_the_rows_is_told_so() {
        let dir = crate::checks::scratch("agent-no-rows");
        assert!(scan(&dir).last().unwrap().starts_with(FILE));
    }

    #[test]
    fn a_file_without_frontmatter_is_named_and_one_with_it_pinned() {
        let dir = crate::checks::scratch("agent-models");
        crate::checks::tests::put(&dir, "a.md", "---\nmodel: opus\n---\n");
        crate::checks::tests::put(&dir, "b.md", "no frontmatter");
        let (got, bad) = pinned(&dir);
        assert_eq!(got.keys().collect::<Vec<_>>(), ["a"]);
        assert!(bad[0].starts_with("b.md: no YAML frontmatter"), "{bad:?}");
    }

    // Asserts CHECK_AGENT_PINS_ITS_TIER.tier_pinned.
    // Asserts CHECK_PROVEN_TO_FIRE.subjects_counted.
    // Asserts AGENT_OMITS_ROOT_CLAUDE_MD.claude_md_omitted.
    #[test]
    fn every_defect_of_the_roster_is_named_with_its_fix() {
        let fm = |pairs: &[(&str, &str)]| {
            pairs
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect()
        };
        let mut seeded = Pinned::new();
        seeded.insert(
            "a".to_owned(),
            fm(&[("model", "inherit"), ("effort", "high")]),
        );
        seeded.insert(
            "b".to_owned(),
            fm(&[("model", "opus"), ("omitClaudeMd", "true")]),
        );
        let tiers: Rows = [
            ("a".to_owned(), row("opus", "high", "judges")),
            ("c".to_owned(), row("fable", "high", "judges")),
        ]
        .into();
        assert!(found(&seeded)[0].contains("only 2 agent files found"));
        let missing = untiered(&seeded, &tiers);
        assert!(missing[0].contains("with no row") && missing[0].contains("\"b\""));
        assert!(missing[1].contains("do not exist") && missing[1].contains("\"c\""));
        assert!(inherited_model(&seeded)[0].contains("\"a\": \"inherit\""));
        assert!(inherited_effort(&seeded)[0].contains("\"b\": \"<missing>\""));
        assert_eq!(disagreeing(&seeded, &tiers), [format!("a: its file says (inherit, high), its row in {FILE} (opus, high) - write both at once: {SET}")]);
        let keeps = claude_md(&seeded, &[("b", "carries it"), ("gone", "no file")]);
        assert!(keeps[0].ends_with("drop the row: b") && keeps[1].ends_with("drop the row: gone"));
        assert!(keeps[2].contains("missing in: [\"a\"]"), "{keeps:?}");
        assert_eq!(claude_md(&seeded, &[("a", "measured")]).len(), 0);
        assert!(malformed(&tiers)[0].contains("c: (fable, high) is no tier"));
    }

    #[test]
    fn a_seeded_hour_long_cache_is_found() {
        let dir = crate::checks::scratch("agent-ttl");
        crate::checks::tests::put(
            &dir,
            ".claude/settings.json",
            r#"{"env": {"CLAUDE_CODE_SUBAGENT_PROMPT_CACHE_TTL": "1h"}, "experimental": {"cacheTtl": "1h"}}"#,
        );
        crate::checks::tests::put(&dir, "scripts/container/x.sh", "cacheTtl: 5m\n");
        crate::checks::tests::put(&dir, "docs/instructions/x.md", "cacheTtl: 1h\n");
        let got = hour_ttl(&ttl_sources(&dir), &dir);
        let said = "a 1-hour subagent cache doubles every write a subagent makes - remove it (feature 383 FR-038)";
        assert_eq!(
            got,
            [".claude/settings.json", "docs/instructions/x.md"].map(|p| format!("{p}: {said}"))
        );
    }

    // Catches a whole roster said to be short.
    // Asserts CHECK_PROVEN_TO_FIRE.subjects_counted.
    #[test]
    fn a_roster_of_every_agent_is_not_said_to_be_short() {
        let dir = karo_os::tempdir::TempDir::new("agent-roster");
        let agents = dir.path().join(".claude/agents");
        std::fs::create_dir_all(&agents).unwrap();
        for n in 0..11 {
            std::fs::write(agents.join(format!("a{n}.md")), "---\nname: a\n---\n").unwrap();
        }
        let (pinned, _) = super::pinned(&agents);
        assert!(super::found(&pinned).is_empty());
    }
}
