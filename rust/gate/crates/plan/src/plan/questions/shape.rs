// THE QUESTIONS OF A FEATURE'S SHAPE (`karo_records::features::shape` reads the shape and the phase). They are asked once, for the feature, at
// the gate where a phase ends: `make feature-shape F=<n> GATE=1` writes the phase's questions into the feature's `shape.md`, refuses while
// one has no answer that can be looked up, then puts the next phase there. The rows of the page's table say which phase asks what; one
// marked `rollout, before it starts` is asked at the gate that opens that phase. The gate that ends an overhaul's trials looks at the trials
// too ([`trials`]).
//
// A TASK is asked none of them. What it is asked ([`added`]) stands in the page's last table, joined to one question in the form of the other
// lists, so that `make decide` and the hand-in ask for its answer as they do for theirs.
//
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.shape_asked_once_a_phase

use std::path::Path;

use karo_records::features::shape::{of, Now, Shape, FILE, OVER, PHASE};

use super::answers::judged_as;
use super::{cells, list, question, table, List, ANSWER, PROMPT, RULES};

// What a task holds of its feature's shape, by the shape's name, as a list like those of its types.
pub const LISTS: &[List] = &[
    list("Overhaul", "docs/process/question-lists/overhaul.md"),
    list("Changeover", "docs/process/question-lists/changeover.md"),
];

fn page(root: &Path, shape: &Shape) -> Result<String, String> {
    std::fs::read_to_string(root.join(shape.page)).map_err(|e| format!("{}: {e}", shape.page))
}

// The heading of the questions of `whose`, a task or a feature, in `phase`, and the line under it.
fn head(whose: &str, shape: &Shape, phase: &str, asked: &[usize]) -> String {
    let asked: Vec<String> = asked.iter().map(ToString::to_string).collect();
    format!(
        "### {whose} Questions: {}, {phase} ({})\n\nHow to answer: {RULES}. Asked: {}.\n\n",
        shape.name,
        shape.page,
        asked.join(", ")
    )
}

// The questions the gate of `now`'s phase asks, as the page `text` has them: number and title. None where a row's question is not there, or no
// row is of the phase.
fn due(text: &str, now: Now) -> Option<Vec<(usize, String)>> {
    let phases = now.shape.phases;
    let (_, rows) = table(text);
    let of_gate = rows.iter().filter(|(_, row)| {
        let (phase, early) = row[2]
            .split_once(',')
            .map_or((row[2], false), |(p, _)| (p, true));
        let at = phases.iter().position(|p| *p == phase.trim());
        at == Some(now.at + usize::from(early))
    });
    let read = |(n, _): &(usize, Vec<&str>)| Some((*n, question(text, *n)?.0));
    let due: Option<Vec<_>> = of_gate.map(read).collect();
    due.filter(|d| !d.is_empty())
}

// The block of questions that `now`'s gate asks of the feature numbered `number`.
fn block(root: &Path, number: &str, now: Now) -> Result<String, String> {
    let phase = now.phase().unwrap_or(OVER);
    let asked = due(&page(root, now.shape)?, now).ok_or_else(|| {
        format!(
            "{}: no question reads as asked at the end of `{phase}`",
            now.shape.page
        )
    })?;
    let numbers: Vec<usize> = asked.iter().map(|(n, _)| *n).collect();
    let questions = asked
        .iter()
        .map(|(n, title)| format!("{n}. **{title}**\n{ANSWER}{PROMPT}\n"));
    Ok(head(number, now.shape, phase, &numbers) + &questions.collect::<String>())
}

// What a task built in `now`'s phase is asked, its id `{T}`; none where the phase adds nothing.
//
// # Errors
// The page that cannot be read, or whose last table has no row for the phase.
pub fn added(root: &Path, now: Now) -> Result<Option<String>, String> {
    let Some(phase) = now.phase() else {
        return Ok(None);
    };
    let text = page(root, now.shape)?;
    let mut lines = text.lines().skip_while(|l| !l.starts_with("| Phase |"));
    let header = lines.next().map(cells).unwrap_or_default();
    let when = header.iter().position(|c| *c == "When");
    let rows = lines.skip(1).take_while(|l| l.starts_with('|')).map(cells);
    let (mut asked, mut due, mut found) = (Vec::new(), "", false);
    for row in rows.filter(|row| row.len() == header.len()) {
        let mut parts: Vec<&str> = row[0].split(',').map(str::trim).collect();
        let all = parts.len();
        parts.retain(|p| {
            !now.shape
                .phases
                .iter()
                .any(|name| name.eq_ignore_ascii_case(p))
        });
        let own = row[0]
            .split(',')
            .any(|p| p.trim().eq_ignore_ascii_case(phase));
        if !own || all == parts.len() {
            continue;
        }
        found = true;
        if row[1] == "nothing" {
            continue;
        }
        due = when.map_or("", |at| row[at]);
        // `Trials, the trial itself`: which of the phase's tasks the row is for
        let whose = parts.first().map_or(String::new(), |p| format!("Of {p}: "));
        asked.push(whose + row[1]);
    }
    if !found {
        return Err(format!(
            "{}: its last table has no row for `{phase}`",
            now.shape.page
        ));
    }
    if asked.is_empty() {
        return Ok(None);
    }
    let note = if due.is_empty() {
        String::new()
    } else {
        format!(" (when: {due})")
    };
    let title = asked.join(" ");
    let head = head("{T}", now.shape, phase, &[1]);
    Ok(Some(format!(
        "\n{head}1. **{title}**{note}\n{ANSWER}{PROMPT}\n"
    )))
}

// `make feature-shape` of the feature at `d` in the tree at `root`: where it stands, and with `end` its phase ended. What to print, and whether
// it is a refusal.
//
// # Errors
// A name that is no shape's, a page that does not read, or a file that cannot be written.
pub(in crate::plan) fn gate(root: &Path, d: &Path, end: bool) -> Result<(String, bool), String> {
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    let number = name.split('-').next().unwrap_or_default();
    let Some(now) = of(d)? else {
        return Ok((
            format!("feature-shape: {name} has no shape, so no gate\n"),
            end,
        ));
    };
    let Some(phase) = now.phase() else {
        return Ok((
            format!("feature-shape: {name}: {} - no gate is left\n", now.told()),
            end,
        ));
    };
    let path = d.join(FILE);
    let kept = std::fs::read_to_string(&path).unwrap_or_default();
    let begun = kept.lines().any(|l| l.starts_with(PHASE));
    let mut text = if begun {
        kept
    } else {
        format!("# {name}: {}\n\n{PHASE} {phase}\n", now.shape.name)
    };
    let wanted = block(root, number, now)?;
    let heading = wanted.lines().next().unwrap_or_default();
    let open = if text.lines().any(|l| l == heading) {
        judged_as(&text, now.shape.name, phase)
    } else {
        "its questions are not written yet: GATE=1 writes them".to_owned()
    };
    let trials = trials::unproven(root, number, &text, now);
    let at = path
        .strip_prefix(root)
        .unwrap_or(&path)
        .display()
        .to_string();
    if !end {
        let left: Vec<String> = [open, trials]
            .into_iter()
            .filter(|w| !w.is_empty())
            .collect();
        let open = if left.is_empty() {
            "all answered: GATE=1 ends the phase".to_owned()
        } else {
            left.join("; ")
        };
        return Ok((
            format!("feature-shape: {name}: {} - {open} ({at})\n", now.told()),
            false,
        ));
    }
    let write = |text: &str| std::fs::write(&path, text).map_err(|e| format!("{at}: {e}"));
    if !text.contains(heading) {
        text += &format!("\n{wanted}");
        write(&text)?;
        return Ok((format!("feature-shape: {name} stays in {phase}: its questions are now in {at}. Answer them there for the whole feature ({} says what settles each), then ask again\n", now.shape.page), true));
    }
    if !open.is_empty() {
        return Ok((format!("feature-shape: {name} stays in {phase} - {open} ({at}). An answer names what was seen, or says `not settled: <what is missing>` ({RULES})\n"), true));
    }
    if !trials.is_empty() {
        return Ok((
            format!("feature-shape: {name} stays in {phase} - {trials} ({at})\n"),
            true,
        ));
    }
    let next = Now {
        at: now.at + 1,
        ..now
    };
    let to = next.phase().unwrap_or(OVER);
    text = text.replacen(&format!("{PHASE} {phase}"), &format!("{PHASE} {to}"), 1);
    // the next gate's questions are there from the start of its phase
    if next.phase().is_some() {
        text += &format!("\n{}", block(root, number, next)?);
    }
    write(&text)?;
    Ok((
        format!(
            "feature-shape: {name}: {phase} is over, now {} - commit {at}\n",
            next.told()
        ),
        false,
    ))
}

// `plan shape <feature> [end]`, by its answer; none for other words.
pub(in crate::plan) fn cli(words: &[String], root: &Path) -> Option<crate::Reply> {
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let (feature, end) = match words[..] {
        ["shape", feature] => (feature, false),
        ["shape", feature, "end"] => (feature, true),
        _ => return None,
    };
    let no = |why: String| crate::plan::reply(String::new(), why, 2);
    let Some(d) = super::super::resolve_feature(feature, root) else {
        return Some(no(format!(
            "feature-shape: no spec directory for {feature}\n"
        )));
    };
    Some(match gate(root, &d, end) {
        Ok((said, false)) => crate::plan::reply(said, String::new(), 0),
        Ok((said, true)) => no(said),
        Err(why) => no(format!("feature-shape: {why}\n")),
    })
}

mod trials;

#[cfg(test)]
mod tests;
