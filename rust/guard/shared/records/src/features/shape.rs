// A FEATURE'S SHAPE AND THE PHASE IT IS IN. How a whole feature runs is its shape (`docs/process/question-lists/shapes.md`): its spec names it
// on a [`LINE`], `**Shape**: Overhaul`, or says `none`, with a reason in brackets where one is wanted. Two of the four go through phases. The
// phase changes with the work and the spec is a reviewed text, so it stands apart, in the feature's own [`FILE`], beside the answers its gates
// were given; with no such file the feature is in its shape's first phase.
//
// A SUCCESSOR TAKES OVER BOTH: where a feature that another's `**Successors**:` line names has no line, or no phase, of its own, the one
// before it is read, and so on back. Nothing is copied, so nothing is forgotten as a successor is made.
//
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.shape_asked_once_a_phase

use std::path::{Path, PathBuf};

use super::lookup::{features, place_of, At, Which};
use super::successors;

// What opens the line of a spec that names the shape.
pub const LINE: &str = "**Shape**:";
// A feature's record of its phase and its gates' answers.
pub const FILE: &str = "shape.md";
// What opens the line of [`FILE`] that says the phase.
pub const PHASE: &str = "**Phase**:";
// The phase of a feature whose last gate is passed.
pub const OVER: &str = "over";
// What a feature of no shape says.
pub const NONE: &str = "none";
// The first feature that owes the line: the next number on the day the line was asked for (2026-12-30). Those before it were begun without.
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.shape_asked_once_a_phase
pub const FIRST: usize = 535;

// A shape: its name, its phases in order, and the page of their questions ("" where it is a label only).
#[derive(Debug, PartialEq, Eq)]
pub struct Shape {
    pub name: &'static str,
    pub phases: &'static [&'static str],
    pub page: &'static str,
}

// The four the GM approved (2026-12-22).
pub const SHAPES: [Shape; 4] = [
    Shape {
        name: "Overhaul",
        phases: &["design", "reference change", "trials", "rollout"],
        page: "docs/process/question-lists/overhaul.md",
    },
    Shape {
        name: "Changeover",
        phases: &["settle", "build", "move", "delete"],
        page: "docs/process/question-lists/changeover.md",
    },
    Shape {
        name: "Target",
        phases: &[],
        page: "",
    },
    Shape {
        name: "Research request",
        phases: &[],
        page: "",
    },
];

// What a spec's line says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Said<'t> {
    // no line
    Nothing,
    // `none`
    Shapeless,
    Shaped(&'static Shape),
    // a word that is no shape's name
    Unknown(&'t str),
}

// The value of the line of `text` that opens with `name`, "" where it has none.
fn value<'t>(text: &'t str, name: &str) -> &'t str {
    let line = text.lines().find_map(|l| l.trim().strip_prefix(name));
    line.map_or("", str::trim)
}

// What the spec `text` says of its shape.
#[must_use]
pub fn said(text: &str) -> Said<'_> {
    let line = value(text, LINE);
    let name = line.split('(').next().unwrap_or_default().trim();
    if line.is_empty() {
        return Said::Nothing;
    }
    if name.eq_ignore_ascii_case(NONE) {
        return Said::Shapeless;
    }
    let found = SHAPES.iter().find(|s| s.name.eq_ignore_ascii_case(name));
    found.map_or(Said::Unknown(line), Said::Shaped)
}

// The names a line may give, for a refusal.
#[must_use]
pub fn names() -> String {
    let names = SHAPES.map(|s| s.name).join(", ");
    format!("{names} or {NONE}")
}

// A feature's shape, and the place of its phase among the shape's: past the last once every gate is passed, and 0 where the shape has none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Now {
    pub shape: &'static Shape,
    pub at: usize,
}

impl Now {
    // The phase it is in, none where the shape has no phases or all are over.
    #[must_use]
    pub fn phase(&self) -> Option<&'static str> {
        self.shape.phases.get(self.at).copied()
    }

    // The shape and the phase as they are written: `Overhaul, trials`.
    #[must_use]
    pub fn told(&self) -> String {
        match self.phase() {
            Some(phase) => format!("{}, {phase}", self.shape.name),
            None if self.shape.phases.is_empty() => self.shape.name.to_owned(),
            None => format!("{}, {OVER}", self.shape.name),
        }
    }
}

// The spec of the feature at `d`, "" where it has none.
fn spec(d: &Path) -> String {
    std::fs::read_to_string(d.join("spec.md")).unwrap_or_default()
}

// The number the feature's directory opens with.
fn number(d: &Path) -> String {
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    name.split('-').next().unwrap_or_default().to_owned()
}

// The feature whose `**Successors**:` line names the one at `d`, none where it follows none.
fn before(root: &Path, d: &Path) -> Option<PathBuf> {
    let own = number(d);
    let all = features(At::Tree(root), Which::All).unwrap_or_default();
    let mut dirs = all.into_iter().map(|f| root.join(f.path));
    dirs.find(|p| number(p) != own && successors(&spec(p)).contains(&own))
}

// What the feature at `d` says of its shape, its own line first and then those of the features it follows.
//
// # Errors
// The name that is no shape's, and where it stands.
pub fn of(d: &Path) -> Result<Option<Now>, String> {
    let (root, _) = place_of(d);
    let mut read: Vec<PathBuf> = Vec::new();
    let mut here = d.to_owned();
    let mut shape: Option<&'static Shape> = None;
    loop {
        let text = spec(&here);
        match (said(&text), shape) {
            (Said::Unknown(word), _) => {
                return Err(format!(
                    "{}/spec.md: `{LINE} {word}` names no shape: {}",
                    here.display(),
                    names()
                ))
            }
            // a feature of no shape follows one, or is one
            (Said::Shapeless, _) => break,
            (Said::Shaped(other), Some(own)) if other != own => break,
            (Said::Shaped(named), _) => shape = Some(named),
            (Said::Nothing, _) => {}
        }
        read.push(here.clone());
        let kept = std::fs::read_to_string(here.join(FILE)).unwrap_or_default();
        let phase = value(&kept, PHASE);
        if let Some(shape) = shape.filter(|s| s.phases.is_empty() || !phase.is_empty()) {
            let at = shape.phases.iter().position(|p| *p == phase);
            let at = at.unwrap_or(if phase == OVER { shape.phases.len() } else { 0 });
            return Ok(Some(Now { shape, at }));
        }
        match before(&root, &here).filter(|p| !read.contains(p)) {
            Some(earlier) => here = earlier,
            None => break,
        }
    }
    Ok(shape.map(|shape| Now { shape, at: 0 }))
}

#[cfg(test)]
mod tests;
