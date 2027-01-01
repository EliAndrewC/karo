// `make project-sample`: the sample project, a small Python program that has nothing to do with this one, made from `tests/sample-project/`
// and added to this running container as any project is (`project_add.rs`). With it the tools are tried on another language.
//
// Its repository is in the laptop's shared folder, with a bare one inside its `.git` as its origin: one folder holds both, so both outlive the
// container, and the origin is reached by the same address before a remake and after.
// PROCESS: NO_MACHINE_PATH_IN_CODE.no_machine_constant

use std::path::Path;

use karo_gate_core::Reply;
use karo_gate_task_base::{git_command, reply, toplevel_or_dot};
use karo_project::projects::Projects;

use crate::project_add;

// What it is called: its row in the list, its path and its folder.
const NAME: &str = "karo-sample";
// Its files, from the top of the tools' tree.
const FILES: &str = "tests/sample-project";
// Its origin, from its folder.
const ORIGIN: &str = ".git/origin.git";

// `git <args>` in `dir`, what it printed. The shared folder is a repository of the GM's own, so git never looks above `dir` for one.
fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let above = dir.parent().unwrap_or(dir);
    let mut ask = git_command();
    ask.env("GIT_CEILING_DIRECTORIES", above)
        .arg("-C")
        .arg(dir)
        .args(args);
    let done = karo_gate_core::spawn::output(&mut ask).map_err(|e| format!("git: {e}"))?;
    if done.status.success() {
        return Ok(String::from_utf8_lossy(&done.stdout).into_owned());
    }
    let why = String::from_utf8_lossy(&done.stderr);
    Err(format!("git {}: {}", args.join(" "), why.trim()))
}

// The repository made in `folder` from the sample's files in the tree at `top`, those that git would track there, committed or not.
fn repository(top: &Path, folder: &Path) -> Result<(), String> {
    let asked = ["ls-files", "-co", "--exclude-standard", "--", FILES];
    let files = git(top, &asked)?;
    for file in files.lines() {
        let to = folder.join(file.trim_start_matches(FILES).trim_start_matches('/'));
        let made = std::fs::create_dir_all(to.parent().unwrap_or(folder));
        made.and_then(|()| std::fs::copy(top.join(file), &to))
            .map_err(|e| format!("{}: {e}", to.display()))?;
    }
    // NAMES MAIN: the sample repository is made with all three branches of a project
    let branches = [
        "{branches.main}",
        "{branches.develop}",
        "{branches.staging}",
    ];
    let [main, develop, staging] = branches.map(karo_project::text);
    let origin = folder.join(ORIGIN).display().to_string();
    let steps: [&[&str]; 8] = [
        &["init", "-q", "-b", main],
        &["add", "-A"],
        &["commit", "-q", "-m", "The sample project"],
        &["branch", develop],
        &["branch", staging],
        &["init", "-q", "--bare", "-b", main, &origin],
        &["remote", "add", "origin", &origin],
        &["push", "-q", "origin", main, develop, staging],
    ];
    steps.iter().try_for_each(|s| git(folder, s).map(drop))
}

fn made(cwd: &Path, link: &[&str], tools: Option<&Path>) -> Result<String, String> {
    let top = toplevel_or_dot(cwd)?;
    let list = Projects::of_tree(&top)?;
    let listed = list.all().iter().find(|p| p.name == NAME);
    // the shared folder is the first of the places
    let folder = listed.map_or_else(|| list.places()[0].join(NAME), |p| p.folder.clone());
    let there = folder.join(ORIGIN).is_dir();
    if !there {
        let empty = std::fs::read_dir(&folder).map_or(true, |mut held| held.next().is_none());
        if !empty {
            let at = folder.display();
            return Err(format!("{at} holds something that this command did not make: look at it, and move it away if the sample is to stand there"));
        }
        if let Err(why) = repository(&top, &folder) {
            // it was empty before, so all in it is this run's
            let _ = std::fs::remove_dir_all(&folder);
            return Err(why);
        }
    }
    let added = project_add::added(&top, [NAME, "", ""], link, tools)?;
    let what = if there {
        "its repository is there already, left as it is"
    } else {
        "its repository is made"
    };
    Ok(format!("{added}{NAME}: {what}\n"))
}

// The command, run in the tree at `cwd`, the link made by `link`, `tools` holding the kept builds.
pub(crate) fn cli(cwd: &Path, link: &[&str], tools: Option<&Path>) -> Reply {
    match made(cwd, link, tools) {
        Ok(done) => reply(done, String::new(), 0),
        Err(why) => reply(String::new(), format!("make project-sample: {why}\n"), 1),
    }
}

#[cfg(test)]
mod tests;
