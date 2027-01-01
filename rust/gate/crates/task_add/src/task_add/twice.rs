// No task is filed twice under one title: `make task-add` refuses a title that an open task bears already, unless `DUPLICATE_OK` says why.

use std::path::Path;

use karo_base::escape::enough;
use karo_records::features::lookup;
use karo_text::names::STANDALONE;
use karo_text::py_text::is_standalone;

use crate::tick::Env;
use crate::{reply, Reply};

// Every open task's file is under here.
const OPEN: &str = "specs/open";

fn on(staged: bool) -> Vec<&'static str> {
    if staged {
        vec![karo_project::text("{branches.staging}")]
    } else {
        vec!["--untracked"]
    }
}

// The task whose own file is `path`, as `<feature> T<n>` or `standalone S<n>`; none for any other file.
fn task_of_file(path: &str) -> Option<String> {
    let file = path.rsplit('/').next()?.strip_suffix(".md")?;
    lookup::task_file(file)
        .map(|(feature, id)| format!("{feature} {id}"))
        .or_else(|| is_standalone(file).then(|| format!("{STANDALONE} {file}")))
}

// The open task that bears `title` already, by its file's path in the tree `root` or on `staging`.
fn titled(root: &Path, title: &str) -> Option<String> {
    let forms = karo_records::features::task_file::forms(&format!("title: {title}"));
    let ask = |staged: bool| {
        let mut words = vec!["grep", "-n", "-F"];
        words.extend(forms.iter().flat_map(|f| ["-e", f.as_str()]));
        let said = crate::git(root, &[&words[..], &on(staged), &["--", OPEN]].concat()).1;
        String::from_utf8_lossy(&said).lines().find_map(|l| {
            let mut parts = l
                .strip_prefix(karo_project::text("{branches.staging}:"))
                .unwrap_or(l)
                .splitn(3, ':');
            let (path, _, text) = (parts.next()?, parts.next()?, parts.next()?);
            forms.iter().any(|f| f == text).then(|| path.to_owned())
        })
    };
    ask(false).or_else(|| ask(true))
}

// `make task-add`'s refusal, nothing written, of a `title` that an open task bears word for word: the same command run again by a filer
// who did not see the first one end, as S2604 was filed beside S2602 (S2973). Asked under the filing's lock, so that two at once are seen.
// PROCESS: BUILDER_REPORT_FIXED_FORMAT.unbuilt_named
pub(super) fn twice(root: &Path, title: &str, env: Env) -> Option<Reply> {
    let path = titled(root, title)?;
    let task = task_of_file(&path)?;
    if escaped(env) {
        return None;
    }
    super::record("blocked", title, "same-title");
    Some(reply(
        String::new(),
        format!(
            "task-add: refused, nothing written - open {task} bears this very title ({path}): it is filed, so name that id in your report; what it lacks goes under it (FOLD_INTO=); another task under one title: DUPLICATE_OK=\"<reason>\"\n"
        ),
        2,
    ))
}

// Whether `DUPLICATE_OK` gives a reason, recorded where it does.
fn escaped(env: Env) -> bool {
    let escape = env("DUPLICATE_OK")
        .map(|w| w.trim().to_owned())
        .unwrap_or_default();
    let given = enough(&escape);
    if given {
        // ESCAPE RECORDED HERE: DUPLICATE_OK
        super::record("escaped", &escape, "DUPLICATE_OK");
    }
    given
}
