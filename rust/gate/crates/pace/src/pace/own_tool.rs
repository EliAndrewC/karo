// WHETHER A TASK CHANGED A TOOL'S OWN CODE, by the files of its commit and the manifests (S2132), for the number of the GM's complaint that tools are
// built again unchanged. Their rule of 2026-12-23: "Unless we are modifying the code for a tool itself, we do not rebuild the tool in a builder."
// So a library that the tool is only built from is none of its code, though [`super::figures::TOOLS`] calls a build over the task's own library due.
//
// The launcher answers the same (`tools_code_edited` and `tools_area_own` in `scripts/hooks/lib/tool-command.sh`) and builds by its answer, so a
// mistake in it would hide itself were it asked here. This is a second answer, of the commit.
//
// A gate crate that several programs hold is that one's whose name it has: `task_brief` is the task program's, and the lane's built again for a change of
// it was what the GM complained of on 2026-12-29 (S2889). One named for none of them is its command's, as `split` is, and no line tells the command that
// was run: such a build is [`Whose::Several`], told apart.
// PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built

use std::collections::BTreeSet;

use super::crates::Crates;

// Where the tools' crates stand, and the libraries they share.
const TOOLS: [&str; 3] = ["rust/gate/", "rust/guard/", "rust/shared/"];
const PROGRAMS: &str = "rust/gate/programs/";
const CRATES: &str = "rust/gate/crates/";
const CORE: &str = "rust/gate/crates/core/";

// Whose code a task changed, for a tool it built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Whose {
    // the tool's own
    Its,
    // a gate crate that other programs hold too and that is named for none
    Several,
    // none of it, or only a library below it
    None,
}

// The directory of the program `name`'s own crate, where it is one whose own code is less than all it is built from. Its first word is the project's name,
// which was another before 2026-12-29.
fn place(name: &str) -> Option<String> {
    let (_, tool) = name.split_once('-')?;
    match tool.split_once('-') {
        Some(("gate", area)) => Some(format!("{PROGRAMS}{area}/")),
        None if tool == "gate" => Some("rust/gate/".to_owned()),
        None if tool == "guard" => Some("rust/guard/".to_owned()),
        None if tool == "rust" => Some(format!("{CRATES}rustc/")),
        _ => None,
    }
}

// Whether `file` is in a crate named for the area of the program at `place`: `task_brief` for `programs/task/`.
fn named(file: &str, place: &str) -> bool {
    let area = place
        .strip_prefix(PROGRAMS)
        .map(|a| a.trim_end_matches('/'));
    let rest = file.strip_prefix(CRATES).zip(area);
    let rest = rest.and_then(|(f, a)| f.strip_prefix(a));
    rest.is_some_and(|r| r.starts_with(['/', '_']))
}

// Whether `file` is of the code a tool is made from: no test and no page.
fn code(file: &str) -> bool {
    !file.contains("tests") && !file.ends_with(".md")
}

// Whose code `files`, a task's, are for the tool `name`, by the crates `tree`.
#[must_use]
pub fn whose(name: &str, files: &[String], tree: &Crates) -> Whose {
    let mut files = files.iter().filter(|f| code(f));
    let Some(place) = place(name) else {
        // another program, a project's: its own are all the crates it is made from but those of the tools
        let theirs = files.filter(|f| !TOOLS.iter().any(|d| f.starts_with(d)));
        let own = tree.changed(&theirs.cloned().collect::<Vec<_>>());
        let program = name.replace('-', "_");
        let its = own.contains(&program) || tree.stands_on(&program, false, &own);
        return if its { Whose::Its } else { Whose::None };
    };
    if place == "rust/guard/" {
        let its = files.any(|f| f.starts_with(&place) && !f.starts_with("rust/guard/shared/"));
        return if its { Whose::Its } else { Whose::None };
    }
    let gate: Vec<String> = files
        .filter(|f| f.starts_with("rust/gate/") && !f.starts_with(CORE))
        .cloned()
        .collect();
    if place == "rust/gate/" && !gate.is_empty() {
        return Whose::Its;
    }
    if gate
        .iter()
        .any(|f| f.starts_with(&place) || named(f, &place))
    {
        return Whose::Its;
    }
    // under either name that its crate had
    let held = |place: &str| -> BTreeSet<String> {
        let roots = tree.changed(&[place.to_owned()]);
        let below = roots.iter().flat_map(|r| tree.below(r, false));
        below.map(str::to_owned).collect()
    };
    let own = tree.changed(&gate);
    let mut mine: BTreeSet<&String> = own.iter().collect();
    let its = held(&place);
    mine.retain(|c| its.contains(*c));
    if mine.is_empty() {
        return Whose::None;
    }
    if !place.starts_with(PROGRAMS) {
        return Whose::Its;
    }
    let common = format!("{PROGRAMS}common/");
    let others = tree.dirs_in(PROGRAMS);
    let others: Vec<&&str> = others
        .iter()
        .filter(|d| **d != place && **d != common)
        .collect();
    let shared = |c: &&String| others.iter().any(|d| held(d).contains(*c));
    if !mine.iter().all(shared) {
        return Whose::Its;
    }
    let nobody = |f: &&String| !others.iter().any(|d| named(f, d));
    let free: Vec<String> = gate.iter().filter(nobody).cloned().collect();
    if tree.changed(&free).iter().any(|c| mine.contains(c)) {
        Whose::Several
    } else {
        Whose::None
    }
}
