// `make project-add NAME=`: a project added to this running container and to the list in the tree it is run in (`karo_project::projects`),
// and made ready for its first task (`builder_tree::new_project`).

use std::path::Path;

use karo_gate_core::{measure::reply, record::repo::utc_now, Reply};
use karo_gate_task_tree::builder_tree::new_project;
use karo_project::projects::{self, Projects};

// Adds the project of `words` (`projects::add`), the link made by `link`, and makes it ready with the kept builds in `tools`. The tools' own
// project has all of it by its own ways.
pub(crate) fn added(
    top: &Path,
    words: [&str; 3],
    link: &[&str],
    tools: Option<&Path>,
) -> Result<String, String> {
    let done = projects::add(top, words, link)?;
    let list = Projects::of_tree(top)?;
    let [name, ..] = words;
    let factory = list.worked()[0].name == name;
    let Some(project) = list.all().iter().find(|p| p.name == name && !factory) else {
        return Ok(done);
    };
    let tools = tools.ok_or("this account has no home, so no build of the tools is found")?;
    let ready = new_project::ready(&project.folder, tools, &utc_now()).map_err(unready(&done))?;
    let other = list.worked().iter().any(|p| p.name == name);
    let last = if other {
        String::new()
    } else {
        format!("{name}: its tasks start once `other` in the list names it\n")
    };
    Ok(format!("{done}{name}: {ready}{last}"))
}

// What is said where the project `done` added could not be made ready.
fn unready(done: &str) -> impl Fn(String) -> String + '_ {
    move |why| {
        format!("{done}it is not ready for a task: {why} - run this again once that is mended")
    }
}

// `karo-gate project-add <name> [<path>] [<folder>]` in the tree at `cwd`, the link made by `link`. One not given, or
// given empty, is the listed project's, or for a new one `/<name>` and `<name>`.
#[must_use]
pub fn cli(args: &[String], cwd: &Path, link: &[&str], tools: Option<&Path>) -> Reply {
    let arg = |i: usize| args.get(i).map_or("", String::as_str);
    let name = arg(0);
    if name.is_empty() {
        let usage =
            "usage: make project-add NAME=<project> [AT=<its path>] [FOLDER=<its folder>]\n";
        return reply(String::new(), usage.to_owned(), 2);
    }
    match added(cwd, [name, arg(1), arg(2)], link, tools) {
        Ok(done) => reply(done, String::new(), 0),
        Err(why) => reply(String::new(), format!("make project-add: {why}\n"), 1),
    }
}

// `karo-gate project-links` in a project's folder `cwd`, asked by each move of the running build (`scripts/hooks/lib/tool-running.sh`): the
// agent files and instructions that the tools gained since it was added linked there, and those they lost unlinked. Nothing is said where there is neither.
#[must_use]
pub fn links_cli(cwd: &Path, tools: Option<&Path>) -> Reply {
    let at = cwd.display();
    match tools.map_or(Ok(0), |tools| new_project::linked_since(cwd, tools)) {
        Ok(0) => reply(String::new(), String::new(), 0),
        Ok(made) => reply(
            format!("project-links: {made} linked or unlinked in {at}\n"),
            String::new(),
            0,
        ),
        Err(why) => reply(String::new(), format!("project-links: {at}: {why}\n"), 1),
    }
}

#[cfg(test)]
mod tests;
