// A BUILD LEFT RUNNING IN A TREE IS ENDED AS THE TREE IS RELEASED (S3726). A builder's build started in the background runs on past its
// hand-in, and a kill of the `make` above it ends nothing below: S3687's ran 30 minutes after its kill, into the next task's hold. So
// every release, a hand-in's among them, sends TERM to each placed cargo (`scripts/gates/placed/cargo`) of the tree: one run from the
// tree, or by the tree's own copy of the script. Its trap then ends cargo's group and writes the build's line under the task it began for.
// The script's children get TERM too, since a shell waiting for a slot takes no signal till the program it waits in ends. A cargo called
// by its full path, and a script of another tree run outside this one, are not found.
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at

use std::path::Path;

use karo_os::signal::{self, Target, SIGTERM};

use super::occupied::parent;

// The placed cargo's path in a tree.
const SCRIPT: &str = "scripts/gates/placed/cargo";

// The pids under `proc` (`/proc`) of `tree`'s placed cargo builds and of their children, in order; never this process or one above it.
fn building(proc: &Path, tree: &Path) -> Vec<u32> {
    let all: Vec<u32> = std::fs::read_dir(proc)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().to_str()?.parse().ok())
        .collect();
    let scripts: Vec<u32> = all
        .iter()
        .copied()
        .filter(|&pid| is_build(&proc.join(pid.to_string()), tree))
        .collect();
    let mut own = vec![std::process::id()];
    while let Some(up) = parent(proc, own[own.len() - 1]).filter(|&u| u > 1 && !own.contains(&u)) {
        own.push(up);
    }
    let mut found: Vec<u32> = all
        .into_iter()
        .filter(|&pid| {
            scripts.contains(&pid) || parent(proc, pid).is_some_and(|up| scripts.contains(&up))
        })
        .filter(|pid| !own.contains(pid))
        .collect();
    found.sort_unstable();
    found
}

// Whether the process of `dir` (`/proc/<pid>`) is a shell running a placed cargo of `tree`'s.
fn is_build(dir: &Path, tree: &Path) -> bool {
    let words = std::fs::read(dir.join("cmdline")).unwrap_or_default();
    let Some(script) = words.split(|&b| b == 0).nth(1) else {
        return false;
    };
    let script = Path::new(std::str::from_utf8(script).unwrap_or_default());
    script.ends_with(SCRIPT)
        && (script.starts_with(tree)
            || std::fs::read_link(dir.join("cwd")).is_ok_and(|c| c.starts_with(tree)))
}

// `tree`'s builds still running are sent TERM; the line that says so, "" where there was none.
pub(super) fn end(proc: &Path, tree: &Path) -> String {
    let pids = building(proc, tree);
    if pids.is_empty() {
        return String::new();
    }
    signal::send_all(
        &pids.iter().map(|&p| Target::Process(p)).collect::<Vec<_>>(),
        SIGTERM,
    );
    format!(
        "builder-tree: a build was still running in {} and is ended ({} process(es))\n",
        tree.display(),
        pids.len()
    )
}

#[cfg(test)]
mod tests {
    use super::{building, end};
    use std::path::Path;
    use std::process::{Command, Stdio};

    // Catches a release that ends another tree's build or a process that is no build, or that leaves a build's waiting child.
    // Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
    #[test]
    fn a_trees_builds_are_told_from_other_processes() {
        let t = karo_os::tempdir::TempDir::new("left-proc");
        let proc = t.path().join("proc");
        let add = |pid: u32, up: u32, cwd: &str, script: &str| {
            let d = proc.join(pid.to_string());
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join("cmdline"), format!("bash\0{script}\0build\0")).unwrap();
            std::fs::write(d.join("stat"), format!("{pid} (bash) S {up} 0")).unwrap();
            std::os::unix::fs::symlink(cwd, d.join("cwd")).unwrap();
        };
        add(10, 1, "/w/b5", "/w/coordinator/scripts/gates/placed/cargo");
        add(11, 10, "/w/b5", "flock");
        add(12, 1, "/scratch", "/w/b5/scripts/gates/placed/cargo");
        add(13, 1, "/w/b50", "/w/b50/scripts/gates/placed/cargo");
        add(14, 1, "/w/b5", "other.sh");
        std::fs::create_dir_all(proc.join("15")).unwrap();
        assert_eq!(building(&proc, Path::new("/w/b5")), [10, 11, 12]);
        assert_eq!(end(&proc, Path::new("/w/none")), "");
    }

    // Catches a build still running after its tree's release.
    // Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
    #[test]
    fn a_running_build_is_ended() {
        let t = karo_os::tempdir::TempDir::new("left-run");
        let tree = std::fs::canonicalize(t.path()).unwrap();
        let script = tree.join("scripts/gates/placed/cargo");
        std::fs::create_dir_all(script.parent().unwrap()).unwrap();
        std::fs::write(&script, "trap 'exit 143' TERM\nsleep 60 &\necho up\nwait\n").unwrap();
        let mut child = Command::new("bash")
            .arg(&script)
            .current_dir(&tree)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut up = String::new();
        std::io::BufRead::read_line(
            &mut std::io::BufReader::new(child.stdout.take().unwrap()),
            &mut up,
        )
        .unwrap();
        assert!(end(Path::new("/proc"), &tree).contains("is ended"));
        assert_eq!(child.wait().unwrap().code(), Some(143));
    }
}
