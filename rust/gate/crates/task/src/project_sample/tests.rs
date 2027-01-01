// Tests of `make project-sample`, in a scratch container: a tools' tree, a shared folder that is itself a repository, and git itself.

use std::path::{Path, PathBuf};

use karo_gate_task_base::with_git;
use karo_os::tempdir::TempDir;

use super::{cli, git};

const LIST: &str = ".settings/project/projects.toml";

// The scratch container: its top, the tools' tree in it, and the shared folder. The sample's path stands in the scratch folder too, by a row
// the list has already, since a new project's would be in `/`.
fn container(tag: &str) -> (TempDir, PathBuf, PathBuf, PathBuf) {
    let dir = TempDir::new(tag);
    let top = dir.path().canonicalize().unwrap();
    let (tools, shared) = (top.join("tools"), top.join("shared"));
    let write = |path: &Path, text: &str| {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    let at = top.display();
    let list = format!("shared = \"{at}/shared\"\nfactory = \"tools\"\nother = \"\"\n[projects.tools]\npath = \"{at}/tools\"\nfolder = \"tools\"\n[projects.karo-sample]\npath = \"{at}/sample\"\nfolder = \"karo-sample\"\n");
    write(&tools.join(LIST), &list);
    write(&tools.join("tests/sample-project/shop/sold.py"), "x = 1\n");
    write(&tools.join("tests/sample-project/.gitignore"), "*.pyc\n");
    write(&tools.join("tests/sample-project/shop/sold.pyc"), "built");
    for file in [".claude/agents/builder.md", "docs/instructions/any-code.md"] {
        write(&tools.join("kept/good/source").join(file), "the tools'\n");
    }
    std::fs::create_dir(&shared).unwrap();
    for repo in [&tools, &shared] {
        git(repo, &["init", "-q", "-b", "main"]).unwrap();
        git(repo, &["commit", "-q", "--allow-empty", "-m", "first"]).unwrap();
    }
    (dir, top, tools, shared)
}

// Catches a sample with no origin, a branch or a file missing, a built file taken along, a link that leads elsewhere, a commit put into the
// repository around it, and a second run that makes it anew over work done there.
// Asserts NO_MACHINE_PATH_IN_CODE.no_machine_constant.
#[test]
fn the_sample_is_a_repository_with_an_origin_at_its_path() {
    let (_dir, top, tools, shared) = container("project-sample");
    let outer = git(&shared, &["rev-parse", "HEAD"]).unwrap();
    let done = cli(&tools, &["ln"], Some(&tools.join("kept")));
    assert_eq!((done.code, done.stderr.as_str()), (0, ""));
    assert!(done.stdout.ends_with("repository is made\n"));
    let at = top.join("sample");
    let folder = shared.join("karo-sample");
    assert_eq!(at.canonicalize().unwrap(), folder);
    let ask = |args: &[&str]| git(&at, args).unwrap();
    assert_eq!(ask(&["ls-files"]), ".gitignore\nshop/sold.py\n");
    assert_eq!(ask(&["status", "--porcelain"]), "");
    let heads = ask(&["ls-remote", "--heads", "origin"]);
    let head = ask(&["rev-parse", "HEAD"]);
    let head = head.trim();
    let each = ["develop", "main", "staging"].map(|b| format!("{head}\trefs/heads/{b}\n"));
    assert_eq!(heads, each.concat());
    assert_eq!(git(&shared, &["rev-parse", "HEAD"]).unwrap(), outer);
    // ready for its first task: a builder's tree starts at `develop`, which has the agent file
    let agent = ask(&["show", "develop:.claude/agents/builder.md"]);
    assert!(agent.ends_with("kept/good/source/.claude/agents/builder.md"));
    assert!(folder.join(".worktrees/coordinator").is_dir());
    // work done there, and the link gone as after a remake
    std::fs::write(at.join("shop/sold.py"), "x = 2\n").unwrap();
    std::fs::remove_file(&at).unwrap();
    let again = cli(&tools, &["ln"], Some(&tools.join("kept")));
    assert!(again.code == 0 && again.stdout.contains("left as it is"));
    let kept = std::fs::read_to_string(at.join("shop/sold.py")).unwrap();
    assert_eq!(kept, "x = 2\n");
}

// Catches a sample with no row in the list made anywhere but in the shared folder.
#[test]
fn a_sample_the_list_does_not_name_stands_in_the_shared_folder() {
    // git is answered from memory from here on
    let _held = karo_gate_core::ci::fixtures::no_repo("project-sample-held");
    let (_dir, _top, tools, shared) = container("project-sample-unlisted");
    let list = std::fs::read_to_string(tools.join(LIST)).unwrap();
    let unlisted = list.split("[projects.karo-sample]").next().unwrap();
    std::fs::write(tools.join(LIST), unlisted).unwrap();
    let folder = shared.join("karo-sample");
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(folder.join("theirs"), "").unwrap();
    let done = cli(&tools, &["ln"], Some(&tools.join("kept")));
    let at = folder.display().to_string();
    assert!(
        done.code == 1 && done.stderr.contains(&at),
        "{}",
        done.stderr
    );
}

// Catches another's files written over, a half-made sample left behind, which a second run would refuse, and a place taken for granted where no
// list says one.
// Asserts NO_MACHINE_PATH_IN_CODE.no_machine_constant.
#[test]
fn a_refused_or_failed_making_leaves_the_folder_as_it_was() {
    let (_dir, top, tools, shared) = container("project-sample-refused");
    let folder = shared.join("karo-sample");
    // git that lists the files and can do nothing else
    let broken = top.join("git-broken");
    let real =
        "#!/bin/sh\ncase \"$*\" in *init*) echo no room >&2; exit 1;; esac\nexec git \"$@\"\n";
    std::fs::write(&broken, real).unwrap();
    let mode = std::os::unix::fs::PermissionsExt::from_mode(0o755);
    std::fs::set_permissions(&broken, mode).unwrap();
    let done = with_git(&broken, || cli(&tools, &["ln"], Some(&tools.join("kept"))));
    assert!(done.code == 1 && done.stderr.contains("no room"));
    assert!(!folder.exists() && !top.join("sample").exists());
    let done = with_git(top.join("no-git"), || super::repository(&tools, &folder));
    assert!(done.unwrap_err().starts_with("git: "));
    // a file that cannot be copied
    std::fs::remove_file(tools.join("tests/sample-project/.gitignore")).unwrap();
    std::os::unix::fs::symlink("nowhere", tools.join("tests/sample-project/lost")).unwrap();
    let done = cli(&tools, &["ln"], Some(&tools.join("kept")));
    assert!(done.code == 1 && done.stderr.contains("karo-sample/lost"));
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(folder.join("theirs"), "").unwrap();
    let done = cli(&tools, &["ln"], Some(&tools.join("kept")));
    assert!(done.code == 1 && done.stderr.contains("did not make"));
    assert!(folder.join("theirs").exists());
    // the verb's own arm, where the list is not there
    std::fs::remove_file(tools.join(LIST)).unwrap();
    let done = crate::cli("project-sample", &[], &tools);
    assert!(done.code == 1 && done.stderr.starts_with("make project-sample: "));
}
