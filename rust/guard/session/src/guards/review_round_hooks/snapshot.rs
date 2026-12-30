// The feature directory's snapshot and the round and pass counts kept beside it, written only once a dispatch goes.

use super::*;

// Each file under `root`, relative to it and in order: those a snapshot holds, then those it leaves out.
pub(super) fn walked(root: &Path) -> (Vec<PathBuf>, Vec<PathBuf>) {
    fn walk_into(dir: &Path, root: &Path, out: &mut (Vec<PathBuf>, Vec<PathBuf>)) {
        for entry in std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
        {
            let path = entry.path();
            if path.is_dir() {
                if entry.file_name() != "__pycache__" {
                    walk_into(&path, root, out);
                }
            } else {
                let held = path
                    .extension()
                    .is_some_and(|e| SNAP_SUFFIXES.iter().any(|s| e == *s))
                    && entry.metadata().is_ok_and(|m| m.len() <= SNAP_MAX_BYTES);
                let side = if held { &mut out.0 } else { &mut out.1 };
                side.extend(path.strip_prefix(root).ok().map(Path::to_path_buf));
            }
        }
    }
    let mut out = (Vec::new(), Vec::new());
    walk_into(root, root, &mut out);
    out.0.sort();
    out.1.sort();
    out
}

pub(super) fn snap_files(root: &Path) -> Vec<PathBuf> {
    walked(root).0
}

pub(super) fn take_snapshot(feature_dir: &Path, snap: &Path) {
    let _ = std::fs::remove_dir_all(snap);
    for rel in snap_files(feature_dir) {
        let dst = snap.join(&rel);
        if let Some(parent) = dst.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::copy(feature_dir.join(&rel), dst);
    }
}

// A file's text with invalid UTF-8 replaced and every line ending made `\n`, so that a line ending alone is no change in the
// diff.
pub(super) fn text_lines(path: &Path) -> String {
    let bytes = std::fs::read(path).unwrap_or_default();
    String::from_utf8_lossy(&bytes)
        .replace("\r\n", "\n")
        .replace('\r', "\n")
}

// Whether `rel` is one of the GM's request files in a feature directory: `request.md` or a part under `request/`.
pub(super) fn is_request(rel: &Path) -> bool {
    rel == Path::new("request.md") || rel.starts_with("request")
}

// What a later round is shown of the feature directory since the snapshot in `state`: the diff, then by path the changed files the
// snapshot did not hold; with `frozen`, without the request's files. Empty where nothing changed. Beside it, how many were named.
pub(super) fn what_changed(state: &Path, feature_dir: &Path, frozen: bool) -> (String, usize) {
    let left_out = |rel: &Path| frozen && is_request(rel);
    let mut unheld = unheld::changed(state, feature_dir);
    unheld.retain(|rel, _| !left_out(rel));
    let mut diff = diff_since(&state.join("snapshot"), feature_dir, |rel| {
        left_out(rel) || unheld.contains_key(rel)
    });
    if diff.is_empty() && !unheld.is_empty() {
        "No file the snapshot holds changed.".clone_into(&mut diff);
    }
    let told = diff.trim_end().to_owned() + &unheld::told(&unheld);
    (told, unheld.len())
}

// The unified diff of the feature directory against its snapshot, without the files `skipped` picks.
pub(super) fn diff_since(
    snap: &Path,
    feature_dir: &Path,
    skipped: impl Fn(&Path) -> bool,
) -> String {
    let mut names: Vec<PathBuf> = snap_files(snap);
    names.extend(snap_files(feature_dir));
    names.sort();
    names.dedup();
    let mut out = String::new();
    for rel in names.into_iter().filter(|r| !skipped(r)) {
        let (old, new) = (
            text_lines(&snap.join(&rel)),
            text_lines(&feature_dir.join(&rel)),
        );
        if old == new {
            continue;
        }
        let shown = rel.to_string_lossy();
        out += &unified(
            &lines_kept(&old),
            &lines_kept(&new),
            &format!("a/{shown}"),
            &format!("b/{shown}"),
        );
    }
    out
}

pub(super) fn read_number(path: &Path) -> Option<u64> {
    std::fs::read_to_string(path).ok()?.trim().parse().ok()
}

pub(super) fn read_round(state: &Path) -> u64 {
    read_number(&state.join("round")).unwrap_or(0)
}

pub(super) fn read_pass(state: &Path) -> u64 {
    read_number(&state.join("pass")).unwrap_or(1)
}

pub(super) fn write_state(state: &Path, round_no: u64) {
    let _ = std::fs::create_dir_all(state);
    let _ = karo_os::file_swap::put(&state.join("round"), format!("{round_no}\n").as_bytes());
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let (y, mo, d, h, mi, s) = civil(secs);
    let _ = karo_os::file_swap::put(
        &state.join("dispatched"),
        format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z\n").as_bytes(),
    );
}

pub(super) fn write_pass(state: &Path, pass_no: u64) {
    let _ = karo_os::file_swap::put(&state.join("pass"), format!("{pass_no}\n").as_bytes());
}

// A ROUND IS SPENT ONLY ON A DISPATCH THAT GOES: the snapshot, the round and the pass are written once the call has passed every
// guard, never at this guard's decision. Written here, they would count a round that no reviewer ran whenever another guard
// refused the dispatch, and the next try would be held as one round later than it is.
// PROCESS: LATER_ROUND_READS_DIFF.spent_when_sent
pub(super) fn kept(
    feature_dir: &Path,
    state: &Path,
    round_no: u64,
    pass_no: Option<u64>,
) -> Answer {
    Answer::OnPass(OnPass {
        apply: commit,
        with: json!({"feature_dir": feature_dir, "state": state, "round": round_no, "pass": pass_no}),
    })
}

// [`kept`]'s write, applied when the protocol merges the guards' answers.
pub(super) fn commit(with: &Value) {
    let path = |key: &str| PathBuf::from(field(with, key));
    let state = path("state");
    take_snapshot(&path("feature_dir"), &state.join("snapshot"));
    unheld::keep(&path("feature_dir"), &state);
    write_state(&state, with["round"].as_u64().unwrap_or(1));
    if let Some(pass_no) = with["pass"].as_u64() {
        write_pass(&state, pass_no);
    }
}
