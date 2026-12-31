// The world of projects worked on that this family's tests judge in; the reader is `karo_hooks::worked`.

use std::path::Path;

use karo_os::tempdir::TempDir;

// Has this test's guards read a list of projects, each a name and its path, under `shared`: `karo` holds the tools, and `other` is worked
// beside it. The list stands in the directory given back.
pub(crate) fn told(tag: &str, shared: &Path, other: &str, projects: &[(&str, &Path)]) -> TempDir {
    let dir = TempDir::new(tag);
    let mut text = format!(
        "shared = \"{}\"\nfactory = \"karo\"\nother = \"{other}\"\n",
        shared.display()
    );
    for (name, path) in projects {
        text += &format!(
            "[projects.{name}]\npath = \"{}\"\nfolder = \"{name}\"\n",
            path.display()
        );
    }
    write(dir.path(), &text);
    karo_text::env::set("KARO_GUARD_TREE", dir.path());
    dir
}

// The container's own world: `karo` and `shop` worked on, `idle` listed and not worked.
pub(crate) fn world(tag: &str) -> TempDir {
    let projects = ["karo", "shop", "idle"].map(|n| (n, format!("/{n}")));
    let projects = projects.each_ref().map(|(n, p)| (*n, Path::new(p)));
    told(tag, Path::new("/host-l7r-repo"), "shop", &projects)
}

fn write(top: &Path, text: &str) {
    std::fs::create_dir_all(top.join(".settings/project")).unwrap();
    std::fs::write(top.join(".settings/project/projects.toml"), text).unwrap();
}
