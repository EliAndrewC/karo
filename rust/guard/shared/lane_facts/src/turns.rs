// The coordinating session's transcripts, as the count of its turns (`make session-turns`, the lane's watch crate) keeps them in the lane's
// directory. The guards read the GM's own messages there, and know nothing of that crate.

use std::path::{Path, PathBuf};

use serde_json::Value;

// The count's file, in the lane's directory.
pub const FILE: &str = "turns.json";

// The transcripts, one the harness has deleted among them; none where nothing is counted yet.
#[must_use]
pub fn transcripts(common: &Path) -> Vec<PathBuf> {
    let at = karo_text::names::lane_dir(common).join(FILE);
    let text = std::fs::read_to_string(at).unwrap_or_default();
    let kept: Value = serde_json::from_str(&text).unwrap_or_default();
    let files = kept["files"].as_object().into_iter().flatten();
    files.map(|(at, _)| PathBuf::from(at)).collect()
}

// The transcript of the session `sid`: `<projects>/<any>/<sid>.jsonl`; none where `sid` is empty or no such file stands. Of two, the one
// written last: the folder is named for the project's path, and a path renamed leaves a copy in the old one that is written no more (S2928).
#[must_use]
pub fn newest(projects: &Path, sid: &str) -> Option<PathBuf> {
    let name = format!("{sid}.jsonl");
    let folders = std::fs::read_dir(projects).ok()?.flatten();
    folders
        .map(|d| d.path().join(&name))
        .filter(|p| !sid.is_empty() && p.is_file())
        .max_by_key(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok())
}

#[cfg(test)]
mod tests {
    use super::{newest, transcripts, FILE};

    // Would catch the copy that a renamed project left behind read as the session's transcript, whichever folder is listed first.
    #[test]
    fn a_session_s_transcript_is_the_copy_written_last() {
        let d = karo_os::tempdir::TempDir::new("facts-newest");
        let write = |folder: &str, age: u64| {
            let at = d.join(folder).join("s1.jsonl");
            std::fs::create_dir_all(d.join(folder)).unwrap();
            let f = std::fs::File::create(&at).unwrap();
            let then = std::time::SystemTime::now() - std::time::Duration::from_secs(age);
            f.set_modified(then).unwrap();
            at
        };
        write("-a", 60);
        let b = write("-b", 5);
        write("-c", 60);
        assert_eq!(newest(&d, "s1"), Some(b));
        let a = write("-a", 0);
        assert_eq!(newest(&d, "s1"), Some(a));
        for sid in ["", "s2"] {
            assert_eq!(newest(&d, sid), None);
        }
        assert_eq!(newest(&d.join("none"), "s1"), None);
    }

    // Would catch the guards looking for the GM's words in no transcript, or failing where nothing is counted yet.
    #[test]
    fn the_transcripts_are_those_of_the_count() {
        let d = karo_os::tempdir::TempDir::new("facts-turns");
        assert!(transcripts(&d).is_empty());
        let lane = karo_text::names::lane_dir(&d);
        std::fs::create_dir_all(&lane).unwrap();
        std::fs::write(lane.join(FILE), r#"{"files": {"/a.jsonl": 3}}"#).unwrap();
        assert_eq!(transcripts(&d), [std::path::PathBuf::from("/a.jsonl")]);
    }
}
