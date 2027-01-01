// Tests of the command line of `make project-add`; what it does is tested beside `karo_project::projects`.

use karo_os::tempdir::TempDir;

use super::{cli, links_cli};

// Catches a path or a folder given and passed over, a refusal told as done, and a call with no name taken for one.
// Asserts NO_MACHINE_PATH_IN_CODE.no_machine_constant.
#[test]
fn a_project_is_added_by_the_words_given() {
    let dir = TempDir::new("project-add");
    let top = dir.path().canonicalize().unwrap();
    let list = top.join(".settings/project/projects.toml");
    std::fs::create_dir_all(list.parent().unwrap()).unwrap();
    let at = top.display();
    let text = format!("shared = \"{at}/shared\"\nfactory = \"tools\"\nother = \"\"\n[projects.tools]\npath = \"{at}/tools\"\nfolder = \"tools\"\n");
    std::fs::write(&list, text).unwrap();
    let ask = |args: &[&str]| {
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        // through the verb's own arm where nothing is to be linked, since that arm links as root
        let done = if args.len() == 3 && !args[1].is_empty() {
            cli(&args, &top, &["ln"], Some(&top.join("kept")))
        } else {
            crate::cli("project-add", &args, &top)
        };
        (done.code, done.stdout, done.stderr)
    };
    assert_eq!(ask(&[]).0, 2);
    let shop = format!("{at}/shop");
    let (code, out, _) = ask(&["shop", &shop, "store"]);
    assert!(code == 0 && out.starts_with("shop: "), "{out}");
    assert!(out.contains("shop: not ready for a task yet"));
    assert!(out.ends_with("start once `other` in the list names it\n"));
    let leads = top.join("shop").canonicalize().unwrap();
    assert_eq!(leads, top.join("shared/store"));
    // neither given: the listed row's own
    let (code, out, _) = ask(&["shop", "", ""]);
    let held = code == 0 && out.starts_with(&format!("shop: {shop} leads"));
    assert!(held, "{out}");
    // the tools' own project is made ready by none of this, and an account with no home has no tools to link
    let own = ["tools".to_owned(), String::new(), String::new()];
    let done = cli(&own, &top, &["ln"], None);
    assert!(done.code == 0 && done.stdout.lines().count() == 1);
    let theirs = ["shop".to_owned()];
    let done = cli(&theirs, &top, &["ln"], None);
    assert!(done.code == 1 && done.stderr.contains("no home"));
    let (code, _, why) = ask(&["shop", "", "shop"]);
    assert!(code == 1 && why.contains("another path or folder"), "{why}");
}

// Catches a project that could not be made ready told as ready, and one that `other` names told it still has to be named.
#[test]
fn a_project_other_names_is_not_told_to_be_named_and_an_unready_one_is_an_error() {
    let dir = TempDir::new("project-add-other");
    let top = dir.path().canonicalize().unwrap();
    let list = top.join(".settings/project/projects.toml");
    std::fs::create_dir_all(list.parent().unwrap()).unwrap();
    let at = top.display();
    let text = format!("shared = \"{at}/shared\"\nfactory = \"tools\"\nother = \"shop\"\n[projects.tools]\npath = \"{at}/tools\"\nfolder = \"tools\"\n[projects.shop]\npath = \"{at}/shop\"\nfolder = \"store\"\n");
    std::fs::write(&list, text).unwrap();
    let ask = |tools: &std::path::Path| {
        let args = ["shop".to_owned()];
        cli(&args, &top, &["ln"], Some(tools))
    };
    let done = ask(&top.join("kept"));
    assert!(
        done.code == 0 && !done.stdout.contains("start once"),
        "{}",
        done.stdout
    );
    let why = super::unready("shop: added\n")("no git".to_owned());
    let held = why.starts_with("shop: added\nit is not ready for a task: no git - ");
    assert!(held, "{why}");
}

// Catches a move of the running build that links nothing of what the tools gained, or whose failure is told as done.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_move_of_the_running_build_links_what_the_tools_gained() {
    let dir = TempDir::new("project-links");
    let top = dir.path().canonicalize().unwrap();
    let (folder, tools) = (top.join("shop"), top.join("tools"));
    let put = |at: &std::path::Path| {
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, "x\n").unwrap();
    };
    let source = tools.join("good/source");
    put(&source.join(".claude/agents/builder.md"));
    put(&source.join("docs/instructions/any-code.md"));
    put(&folder.join("bread.py"));
    for words in [
        &["init", "-q", "-b", "main"][..],
        &["add", "-A"],
        &["commit", "-q", "-m", "the shop"],
    ] {
        let done = karo_gate_task_base::git_out(&folder, words).unwrap();
        assert!(done.status.success());
    }
    let now = "2027-01-01T00:00:00Z";
    karo_gate_task_tree::builder_tree::new_project::ready(&folder, &tools, now).unwrap();
    let ask = |tools: Option<&std::path::Path>| {
        let done = links_cli(&folder, tools);
        (done.code, done.stdout, done.stderr)
    };
    let none = (0, String::new(), String::new());
    assert_eq!(ask(None), none);
    assert_eq!(ask(Some(&tools)), none);
    put(&source.join(".claude/agents/analysis-read.md"));
    let said = format!(
        "project-links: 1 linked or unlinked in {}\n",
        folder.display()
    );
    assert_eq!(ask(Some(&tools)), (0, said, String::new()));
    let (code, out, why) = ask(Some(&top));
    assert!(code == 1 && out.is_empty() && why.starts_with("project-links: "));
}
