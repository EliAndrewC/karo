// WHAT PROMOTION'S CHECKS FOUND THAT STOPS NOBODY IS FILED. A check that judges a rule of ours tells by itself which of its findings are to hold
// `develop`; each other is a line of its green run that opens with words of its own, a JSON record after them. As the next batch begins the
// lines of the two batches before it are read here, and each thing they name is left among what waits to be filed (`watched.rs`), one task a
// thing: a filing that fails waits there and is tried again. A thing whose task is open on `staging`, or was open in the batch's own snapshot,
// which a mend may have closed since, is left out. Two kinds are read: a crate's tests on the real git (`git_tests.rs`), and the steps of a
// builder that their list does not cover ([`steps`]).
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.no_test_red_filed

use std::collections::BTreeMap;

use karo_gate_checks::checks::builder_steps::readers::saving;
use karo_gate_land_base::branches::STAGING;
use karo_lane_facts::watch_filing::Filing;
use karo_text::layout::Layout;
use serde_json::Value;

use super::again::{on_lines, open_at, ran};
use super::beside::Files;
use crate::log;
use crate::tier::{at, lines};

// A kind of finding: what opens its line, and the field of the record that names the thing.
pub(super) struct Kind {
    pub(super) said: &'static str,
    pub(super) field: &'static str,
}

// What `make builder-steps` says is to be filed (`karo_gate_checks`'s `builder_steps.rs`).
const STEPS: Kind = Kind {
    said: "check-builder-steps: TO FILE ",
    field: "step",
};

// Leaves to be filed each thing of `kind` that the batch `check-<nth>`, or the one before it, said, as `filing` makes it of the thing's name, the
// batch's id and the records.
//
// # Errors
// A filing that could not be kept.
pub(super) fn kept(
    t: &Files,
    nth: usize,
    kind: &Kind,
    filing: &dyn Fn(&str, &str, &[Value]) -> Filing,
) -> Result<(), String> {
    let tree = Layout::from_common(t.common).coordinator();
    let mut found = BTreeMap::new();
    for n in [nth.saturating_sub(1), nth] {
        let id = format!("check-{n}");
        // the batch's own run is read last, after the runs of its search, which hold a part of its changes
        for (_, text) in ran::texts(t.common, &id) {
            let mut here: BTreeMap<String, Vec<Value>> = BTreeMap::new();
            for r in on_lines(&text, kind.said) {
                let name = r[kind.field].as_str().unwrap_or_default().to_owned();
                here.entry(name).or_default().push(r);
            }
            found.extend(
                here.into_iter()
                    .map(|(name, all)| (name, (id.clone(), all))),
            );
        }
    }
    if found.is_empty() {
        return Ok(());
    }
    // the log is not held through the filings, which are made beside a run whose checks give the runner's memory back
    let log = log::read(t.common);
    let cuts = lines(&log).into_iter().filter(|l| {
        let id = l["id"].as_str().unwrap_or_default();
        l["event"] == "snapshot" && found.values().any(|(of, _)| of == id)
    });
    let cuts: Vec<Value> = cuts.cloned().collect();
    drop(log);
    for (name, (id, records)) in found {
        let one = filing(&name, &id, &records);
        let cut = cuts.iter().find(|l| l["id"] == id.as_str());
        let snapshot = cut.and_then(|l| l["snapshot"].as_str()).unwrap_or(*STAGING);
        let open = |rev: &str| open_at(&tree, rev, &one.header()).is_some();
        if !open(*STAGING) && !open(snapshot) {
            at(t.common, one.keep(t.common))?;
        }
    }
    Ok(())
}

// The same of the steps of a builder that their list does not cover.
//
// # Errors
// A filing that could not be kept.
pub(super) fn steps(t: &Files, nth: usize) -> Result<(), String> {
    kept(t, nth, &STEPS, &|name, id, records| {
        let whole = records.iter().any(|r| r["ended"].is_string());
        Filing {
            benefit: saving(t.common, *STAGING, name, whole),
            ..step(name, id, records)
        }
    })
}

// The filing of the builders' step `step`, as the batch `id` said it in `records`. `develop` compares a row no more once it holds it, so the task
// asks for the verdict itself and not for a check that is quiet.
fn step(step: &str, id: &str, records: &[Value]) -> Filing {
    let what = records.iter().filter_map(|r| r["what"].as_str());
    let what: Vec<&str> = what.collect();
    // PROCESS: BUILDER_STEP_WEIGHED.until_said
    let ended = records.iter().find_map(|r| r["ended"].as_str());
    let gone = ended.map_or_else(String::new, |until| {
        format!("; {until}, until which it stood, is no open task")
    });
    // A title holds no colon and at most 120 characters, so the name loses its colon and the words around it are few.
    // PROCESS: BUILDER_STEP_WEIGHED.row_judged
    let name = step.replace(':', "");
    let (title, rule) = match ended {
        Some(_) => (
            format!("take out the builders' step {name:?} or restate its need"),
            "serves BUILDER_STEP_WEIGHED.until_said",
        ),
        None => (
            format!("cut back the builders' step {name:?} or restate its row"),
            "serves BUILDER_STEP_WEIGHED.row_judged",
        ),
    };
    Filing {
        key: format!("builders-step {step}"),
        mark: format!("builders-step {step}"),
        title,
        note: format!("in {id}: {}{gone}", what.join("; ")),
        asks: "Every builder pays for the step until this is done. First ask whether it need be a builder's at all (docs/process/builder-step-checklist.md): cut it, or take it out. What stays stands in its row, adopted by builder-step-check (make builder-step-judged). It is done when `make builder-steps` names it no more and its row holds that verdict.".to_owned(),
        rule: rule.to_owned(),
        saves_tokens: true,
        first: true,
        ..Filing::default()
    }
}
