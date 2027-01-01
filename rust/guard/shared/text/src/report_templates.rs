// THE TEMPLATES OF REPORTS: which files under `.settings/` hold a report's words, order and look, and the command that says whether each
// reads. A change of one alone builds nothing, so it is taken as a document from a light tree
// (`rust/gate/crates/comments/src/comment_form/only.rs`), filed as one (`rust/gate/crates/task_add/src/task_add/compiler.rs`) and made by the
// coordinating session itself (`rust/guard/shared/paths/src/coordinator.rs`). All three ask here.
//
// A report is known by the form of its files' names, `<make target>.{html,txt}.jinja` with its words beside them, and not by a list, so a new
// one named as the others are needs no line here. It opens with no other setting: a `.jinja` of no known report is code.

use crate::settings_dir;

// Git's pathspecs for every template, and some files that are none: what comes back is asked of [`checks`].
pub const PATHSPECS: [&str; 5] = [
    "docs/settings/status-line.jinja",
    ".settings/status-line.jinja",
    ":(glob).settings/ttt/*",
    ":(glob).settings/report-parts.*",
    ":(glob).settings/*-report.*",
];

// The commands that say in a second or so whether `path`, from the tree's top, reads, each run in that tree: several for a file that several
// reports share, none for a file that is no report's template.
// PROCESS: REPORT_TO_GM_READS_ALONE.reworded_without_build
#[must_use]
pub fn checks(path: &str) -> Vec<String> {
    let path = settings_dir::named(path);
    let check = |report: &str| format!("make {report} CHECK=1");
    let (name, form) = path
        .strip_prefix(".settings/")
        .and_then(|file| file.split_once('.'))
        .unwrap_or_default();
    match (name, form) {
        ("status-line", "jinja") => vec![format!("make status-line DRAFT={path}")],
        ("ttt/report" | "ttt/page", "jinja") | ("ttt/words", "toml") => vec![check("ttt")],
        ("report-parts", "html.jinja" | "txt.jinja") => {
            vec![check("promotion-report"), check("validation-report")]
        }
        (report, "html.jinja" | "txt.jinja" | "toml")
            if report.ends_with("-report") && !report.contains('/') =>
        {
            vec![check(report)]
        }
        _ => Vec::new(),
    }
}

// Whether `path`, from the tree's top, is a report's template.
#[must_use]
pub fn is(path: &str) -> bool {
    !checks(path).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Would catch a report whose template is turned away as code, and a setting of the tools let through as a template.
    // Asserts REPORT_TO_GM_READS_ALONE.reworded_without_build.
    #[test]
    fn each_report_s_template_names_its_check_and_no_other_setting_is_one() {
        let status = "make status-line DRAFT=.settings/status-line.jinja";
        let both = [
            "make promotion-report CHECK=1",
            "make validation-report CHECK=1",
        ];
        for (path, want) in [
            (".settings/status-line.jinja", &[status][..]),
            ("docs/settings/status-line.jinja", &[status]),
            (".settings/ttt/report.jinja", &["make ttt CHECK=1"]),
            (".settings/ttt/page.jinja", &["make ttt CHECK=1"]),
            (".settings/ttt/words.toml", &["make ttt CHECK=1"]),
            (".settings/report-parts.html.jinja", &both),
            (".settings/report-parts.txt.jinja", &both),
            (".settings/promotion-report.txt.jinja", &both[..1]),
            (".settings/validation-report.html.jinja", &both[1..]),
            (
                ".settings/usage-report.toml",
                &["make usage-report CHECK=1"],
            ),
            // a report made later, its files named as the others' are
            (
                ".settings/other-report.html.jinja",
                &["make other-report CHECK=1"],
            ),
        ] {
            assert_eq!(checks(path), want, "{path}");
            assert!(is(path));
        }
        for path in [
            ".settings/other.jinja",
            ".settings/switches.toml",
            ".settings/ttt/other.toml",
            ".settings/status-line.toml",
            ".settings/usage-report.json",
            ".settings/project/a-report.toml",
            "docs/status-line.jinja",
            "rust/gate/crates/lane/src/segment/format/built_in.jinja",
            "promotion-report.html.jinja",
        ] {
            assert!(!is(path), "{path}");
        }
    }
}
