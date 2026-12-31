// The files that stand in another project's repository, which the tools here still name since they serve both: the list `files-elsewhere`
// of `.settings/project/names.toml`.

use std::path::Path;

use super::Names;

impl Names {
    // Whether the path `path`, or a folder it is in, is listed as standing in another project's repository. A committed list, so a check
    // answers the same wherever that project's tree stands.
    #[must_use]
    pub fn stands_elsewhere(&self, path: &str) -> bool {
        let listed = self.list("files-elsewhere");
        listed.iter().any(|l| Path::new(path).starts_with(l))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Would catch a listed file asked for here, one of a listed folder too, and a name that only opens as a listed one let by.
    #[test]
    fn a_file_of_another_project_is_known_by_the_list() {
        let list = "[lists]\nfiles-elsewhere = [\"pool\", \"docs/a.md\"]\n";
        let names = Names::read(list).unwrap();
        assert!(names.stands_elsewhere("docs/a.md") && names.stands_elsewhere("pool/CLAUDE.md"));
        assert!(!names.stands_elsewhere("docs/a.md2") && !names.stands_elsewhere("pools/x"));
        assert!(!Names::read("").unwrap().stands_elsewhere("pool"));
    }
}
