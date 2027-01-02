// Each relative link of a `.md` file under `docs/` or `pool/` resolves from the file's own directory.
//
// A page that is moved, or split into a directory of its own, keeps its links as they were written, and each then points one level off; a
// deleted file leaves dead the links to it. A link to a directory resolves where the directory stands, so a link to a deleted file may be
// pointed at the nearest directory of its old path. A page in a hidden directory below one of the trees is not read: no tracked page stands in
// one, and a tool's leftovers that git ignores do (a map roll's `.roll-*`).
//
// A page that is a link out of the tree is not read either: it is another project's, whose own links hold where it stands. A project that has none
// of the tools holds their instructions so, and was red on a link of theirs it could not mend (S3635).
//
// A saved measurement is read as any page is: a page copied into one, as into the prompts of an estimate, has its links repointed (S3435).

use std::path::Path;

use super::{files_under, re, read, rel};

// The directories whose `.md` files are checked, at every depth: the guidance and process pages, and the pool's notes.
static TREES: karo_project::Kept<[&str; 5]> = karo_project::Kept::new(|| {
    [
        "docs",
        karo_text::settings_dir::NEW,
        karo_text::logs_dir::DIR,
        karo_project::text("{folders.data}"),
        karo_project::text("{folders.made}"),
    ]
});

// A markdown link's target: what stands between `](` and the next `)`.
const LINK: &str = r"\]\(([^)]*)\)";

// A target that is not a relative path: an absolute path, an anchor within the file, or a URL (`https:`, `mailto:`).
const NOT_RELATIVE: &str = r"^(?:/|#|[A-Za-z][A-Za-z0-9+.-]*:)";

// Whether `page` stands in a hidden directory below `tree`, whose own name may be hidden (`.settings`).
fn in_hidden_dir(page: &Path, tree: &Path) -> bool {
    page.parent()
        .and_then(|dir| dir.strip_prefix(tree).ok())
        .is_some_and(|dir| dir.iter().any(|d| d.to_string_lossy().starts_with('.')))
}

// Whether `page` is a link to a file outside the tree at `top`.
fn elsewhere(page: &Path, top: &Path) -> bool {
    page.is_symlink() && std::fs::canonicalize(page).is_ok_and(|at| !at.starts_with(top))
}

// Each relative link target in each `.md` file under `docs/`, `.settings/` and `pool/` of `root` that resolves to no file or directory from that
// file's own directory, as `<file>:<line>: <target> ...`, naming its fix.
// PROCESS: DOCUMENT_LINKS_RESOLVE.relative_link_checked
pub(in crate::checks) fn scan(root: &Path) -> Vec<String> {
    let (link, not_relative) = (re(LINK), re(NOT_RELATIVE));
    let top = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let mut out = Vec::new();
    let pages = TREES.iter().flat_map(|t| {
        let tree = root.join(t);
        let mut pages = files_under(&tree, ".md");
        pages.retain(|page| !in_hidden_dir(page, &tree) && !elsewhere(page, &top));
        pages
    });
    for page in pages {
        let at = page.parent().unwrap_or(root);
        for (n, line) in read(&page).lines().enumerate() {
            for caps in link.captures_iter(line).map_while(Result::ok) {
                let target = &caps[1];
                let path = target.split('#').next().unwrap_or_default();
                if path.is_empty()
                    || not_relative.is_match(target).unwrap_or(true)
                    || at.join(path).exists()
                {
                    continue;
                }
                out.push(format!("{}:{}: {target} resolves to no file from the page's own directory - repoint it at the file's present path, counting the ../ levels from this page, or drop the link where the file is gone", rel(&page, root), n + 1));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // Catches a root that cannot be resolved ending the scan in place of finding nothing there.
    // Asserts DOCUMENT_LINKS_RESOLVE.relative_link_checked.
    #[test]
    fn a_root_that_is_not_there_holds_no_broken_link() {
        assert!(scan(Path::new("/no/such/root")).is_empty());
    }

    // Asserts DOCUMENT_LINKS_RESOLVE.relative_link_checked.
    #[test]
    fn a_link_one_level_off_or_to_a_deleted_file_is_caught() {
        let dir = crate::checks::scratch("md-links");
        crate::checks::tests::put(&dir, "docs/process/worktrees.md", "");
        crate::checks::tests::put(&dir, "tests/hooks/test-x.sh", "");
        std::fs::create_dir_all(dir.join("rust/guard")).unwrap();
        crate::checks::tests::put(
        &dir,
        "docs/process/guards/01-guard-table.md",
        "| a | [w](worktrees.md#top) [r](../rust/guard/) [u](https://x.org/) [h](#here) [abs](/etc) []() |\n\
         | b | [w](../worktrees.md) [r](../../../rust/guard/) [f](../worktrees.md#top) |\n",
    );
        crate::checks::tests::put(
            &dir,
            "docs/process/X/history.md",
            "[t](../../tests/hooks/test-x.sh) [t](../../../tests/hooks/test-x.sh)\n",
        );
        crate::checks::tests::put(
            &dir,
            "pool/m/m.notes.md",
            "[p](../../map-data/tools/pack_audit/CLAUDE.md)\n",
        );
        crate::checks::tests::put(&dir, "elsewhere/x.md", "[n](nowhere.md)\n");
        crate::checks::tests::put(&dir, "docs/settings/a.md", "[n](../process/none.md)\n");
        // moved, it is read in its new place and not again through the link
        karo_gate_core::ci::fixtures::settings_moved(&dir);
        let fix = "resolves to no file from the page's own directory - repoint it at the file's present path, counting the ../ levels from this page, or drop the link where the file is gone";
        assert_eq!(
            scan(&dir),
            [
                format!("docs/process/X/history.md:1: ../../tests/hooks/test-x.sh {fix}"),
                format!("docs/process/guards/01-guard-table.md:1: worktrees.md#top {fix}"),
                format!("docs/process/guards/01-guard-table.md:1: ../rust/guard/ {fix}"),
                format!(".settings/a.md:1: ../process/none.md {fix}"),
                format!("pool/m/m.notes.md:1: ../../map-data/tools/pack_audit/CLAUDE.md {fix}"),
            ]
        );
    }

    // Catches a project red on a dead link in a page of the tools', which it holds as a link, and one let off its own page read through a link.
    // Asserts DOCUMENT_LINKS_RESOLVE.relative_link_checked.
    #[test]
    fn a_page_linked_from_another_project_is_not_read() {
        let dir = crate::checks::scratch("md-links-linked");
        for page in ["tools/docs/a.md", "shop/own/b.md"] {
            crate::checks::tests::put(&dir, page, "[n](none.md)\n");
        }
        let shop = dir.join("shop");
        std::fs::create_dir(shop.join("docs")).unwrap();
        for (to, name) in [("tools/docs/a.md", "a.md"), ("shop/own/b.md", "b.md")] {
            std::os::unix::fs::symlink(dir.join(to), shop.join("docs").join(name)).unwrap();
        }
        let found = scan(&shop);
        assert!(found.len() == 1 && found[0].starts_with("docs/b.md:1: "));
    }

    // Catches a scan that reads a roll's ignored leftovers, or that takes a hidden tree (`.settings`) or a hidden file for one of them.
    // Asserts DOCUMENT_LINKS_RESOLVE.relative_link_checked.
    #[test]
    fn a_page_in_a_hidden_folder_below_a_tree_is_not_read() {
        let dir = crate::checks::scratch("md-links-hidden");
        for page in [
            "pool/hamlets/m/.roll-x1/m.notes.md",
            "pool/hamlets/m/.roll-x1/deeper/m.notes.md",
            "docs/.left/a.md",
            ".settings/.left/a.md",
            ".settings/a.md",
            "docs/.a.md",
            "pool/hamlets/m/m.notes.md",
        ] {
            crate::checks::tests::put(&dir, page, "[n](none.md)\n");
        }
        let found = scan(&dir);
        let pages: Vec<&str> = found.iter().filter_map(|p| p.split(':').next()).collect();
        assert_eq!(
            pages,
            ["docs/.a.md", ".settings/a.md", "pool/hamlets/m/m.notes.md"]
        );
    }
}
