// A FAULT OF THE TOOLS' OWN, FOUND IN ANOTHER PROJECT (`make task-add FACTORY=1`). A builder or a session at work in another project's tree files
// it from there, and it belongs in the queue of the project that holds the tools, where the one who can mend it looks. So the same filing is
// run in that project's coordinator's tree, by its own launcher, as one made there: it is asked the same questions and goes onto `staging` at
// once. The task's text then ends its details with the project it was found in and the build of the tools that ran there.
//
// In the tools' own project `FACTORY=1` is an ordinary filing.
// PROCESS: DEFECTS_FIXED_WHERE_FOUND.factory_fault_to_factory

use std::path::{Path, PathBuf};

use karo_os::kept_build;
use karo_project::projects::Projects;
use karo_text::layout::{common_dir, Layout};
use karo_text::py_text::strip;

use super::{asks, own_file::refusal};
use crate::tick::Env;
use crate::Reply;

// The variable `FACTORY=` is handed on in.
const ASKED: &str = "TASK_FACTORY";

// The variable that tells the filing in the tools' tree where the fault was found.
const FOUND_IN: &str = "TASK_FOUND_IN";

// What a command started in the project's tree was told of that tree or its feature, and one in the tools' tree is not to go by.
const TOLD: [&str; 8] = [
    // a builder's own build is of its tree: handed on, it had the tools' tree compile its programs for minutes
    "KARO_GATE_OWN_BUILD",
    "KARO_PROJECT_TREE",
    "KARO_GATE_TREE",
    "KARO_GATE_STARTED",
    "KARO_GATE_FRESH",
    "KARO_GATE_BUILD",
    "SPECIFY_FEATURE",
    "SPECIFY_FEATURE_DIRECTORY",
];

// Where a fault goes: the coordinator's tree of the tools' project, and the words that say where it was found.
struct Away {
    tree: PathBuf,
    found: String,
}

// The filing by `words` from `cwd` as made in the tools' project; none where it is not asked for, or `cwd` is in that project.
#[must_use]
pub fn away(words: &[String], cwd: &Path, env: Env) -> Option<Reply> {
    let given = asks::given(env, ASKED).unwrap_or_default();
    let to = match strip(&given) {
        "" | "0" => return None,
        "1" => found(cwd),
        other => Err(format!("FACTORY={other}: give 1 for yes, 0 for no")),
    };
    match to {
        Ok(to) => to.map(|to| filed(words, &to)),
        Err(why) => Some(refusal(&why)),
    }
}

fn found(cwd: &Path) -> Result<Option<Away>, String> {
    let build = build().ok_or("no kept build of the tools says which project is theirs")?;
    let line = |name: &str| {
        let at = build.join(name);
        let text = std::fs::read_to_string(&at).map_err(|e| format!("{}: {e}", at.display()))?;
        Ok::<_, String>(text.trim().to_owned())
    };
    let checkout = PathBuf::from(line(MARK)?);
    let common =
        common_dir(&checkout).ok_or_else(|| format!("{} is no repository", checkout.display()))?;
    let tree = Layout::from_common(&common).coordinator();
    // the tools' own list: a project's tree may hold an old copy of it
    let list = Projects::of_tree(&tree)?;
    let (project, _) = list.find(cwd).ok_or_else(|| {
        format!("{} is in no project that {}'s list of projects has, so the task could not say where the fault was found: make project-add there adds one", cwd.display(), tree.display())
    })?;
    if list.worked().first().is_some_and(|own| *own == project) {
        return Ok(None);
    }
    let commit = line("commit")?;
    let commit: String = commit.chars().take(10).collect();
    let found = format!(
        "Found while working on the project `{}`, on the build `{commit}` of the tools.",
        project.name
    );
    Ok(Some(Away { tree, found }))
}

// The file of a kept build that names the checkout it serves.
const MARK: &str = "main-checkout";

// The kept build this program was started from, else the running one.
fn build() -> Option<PathBuf> {
    let started = karo_text::env::opt("KARO_GATE_STARTED").map(PathBuf::from);
    let beside = started.and_then(|exe| Some(exe.parent()?.to_path_buf()));
    beside
        .filter(|at| at.join(MARK).is_file())
        .or_else(|| Some(kept_build::link(&kept_build::tools()?)))
}

// The command that files `words` there.
pub(super) fn command(words: &[String], tree: &Path, found: &str) -> std::process::Command {
    let mut asked = kept_build::start(tree);
    for name in TOLD {
        asked.env_remove(name);
    }
    asked
        .arg("task-add")
        .args(words)
        .env(FOUND_IN, found)
        .current_dir(tree);
    asked
}

fn filed(words: &[String], to: &Away) -> Reply {
    let mut asked = command(words, &to.tree, &to.found);
    match karo_os::spawn::output(&mut asked) {
        Ok(ran) => Reply {
            stdout: String::from_utf8_lossy(&ran.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&ran.stderr).into_owned(),
            code: ran.status.code().unwrap_or(2),
        },
        Err(e) => refusal(&format!("{} could not run: {e}", to.tree.display())),
    }
}

// `details` with where the fault was found after them, for a filing that [`away`] started.
pub(super) fn placed(details: &str, env: Env) -> String {
    let found = env(FOUND_IN).unwrap_or_default();
    format!("{details}\n\n{found}").trim().to_owned()
}
