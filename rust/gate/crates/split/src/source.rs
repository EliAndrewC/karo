// Where the files of the tree judged are read from: a work tree on the disk.

use std::path::PathBuf;

use karo_gate_tree::checks::git_z;

#[derive(Debug, Clone)]
pub struct Source(pub PathBuf);

impl Source {
    // The text of the file at `path`; none where there is no such file, or it holds no text.
    #[must_use]
    pub fn text(&self, path: &str) -> Option<String> {
        std::fs::read_to_string(self.0.join(path)).ok()
    }

    // The text of each file of `paths`; "" for one that is not there.
    #[must_use]
    pub fn texts(&self, paths: &[&str]) -> Vec<String> {
        let text = |p: &&str| self.text(p).unwrap_or_default();
        paths.iter().map(text).collect()
    }

    // Every file git tracks there; none where git cannot say.
    #[must_use]
    pub fn tracked(&self) -> Option<Vec<String>> {
        git_z(&self.0, &["ls-files", "-z"])
    }

    // What messages call the file at `path`.
    #[must_use]
    pub fn named(&self, path: &str) -> String {
        self.0.join(path).display().to_string()
    }

    // The process decisions' `ident.json` files that are there, by path.
    pub(crate) fn idents(&self, folder: &str) -> Vec<String> {
        let below = std::fs::read_dir(self.0.join(folder)).into_iter().flatten();
        let names = below.flatten().map(|f| f.file_name());
        let paths = names.map(|n| format!("{folder}/{}/ident.json", n.to_string_lossy()));
        let mut found: Vec<String> = paths.filter(|p| self.0.join(p).is_file()).collect();
        found.sort();
        found
    }
}
