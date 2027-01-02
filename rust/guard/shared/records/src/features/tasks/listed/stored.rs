// THE SPEC ROOT'S TEXTS KEPT PLAIN ON DISK, each by its object's id, for the next process that asks many. Every `make builder-next` and
// `make queue` had git unpack the same 5,900 texts, 31 MB, 1.5 s of processor time (S1002, 2027-01-02). An id names its content, so a text
// kept never goes stale.
//
// ONE FILE, WRITTEN WHOLE AND PUT IN ONE STEP: a line with the length of the index, the index, a line `<id> <length>` a text, and the texts
// in that order. It is written again once [`MANY`] texts asked at once are not in it, with those the revision still holds; fewer are left to
// git each time. A file that does not read as said is as none, and one that cannot be written costs the next process git's reading.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::os::unix::fs::FileExt as _;
use std::path::{Path, PathBuf};

use super::Files;

// The texts asked at once from which the file is read, and lacking which it is written again. It moves cost alone.
// PROCESS: GUESS
pub(super) const MANY: usize = 256;

// The file, under the git common directory.
pub(super) const FILE: &str = "karo-cache/spec-texts";

// What the file holds: each text's place and length by its id.
struct Store {
    file: File,
    at: HashMap<String, (u64, usize)>,
}

impl Store {
    fn open(path: &Path) -> Option<Self> {
        let file = File::open(path).ok()?;
        let mut head = [0; 16];
        file.read_exact_at(&mut head, 0).ok()?;
        let size: usize = std::str::from_utf8(&head).ok()?.trim().parse().ok()?;
        let mut from = (head.len() + size) as u64;
        let whole = file.metadata().ok()?.len();
        let mut index = vec![0; usize::try_from(from.min(whole)).ok()? - head.len()];
        file.read_exact_at(&mut index, head.len() as u64).ok()?;
        let mut at = HashMap::new();
        for line in std::str::from_utf8(&index).ok()?.lines() {
            let (id, size) = line.split_once(' ')?;
            let size: usize = size.parse().ok()?;
            at.insert(id.to_owned(), (from, size));
            from += size as u64;
        }
        (from == whole).then_some(Self { file, at })
    }

    fn text(&self, id: &str) -> Option<String> {
        let (from, size) = self.at.get(id)?;
        let mut text = vec![0; *size];
        self.file.read_exact_at(&mut text, *from).ok()?;
        String::from_utf8(text).ok()
    }
}

// The file's bytes for `texts`.
fn written(texts: &[(&str, String)]) -> Vec<u8> {
    let index: String = texts
        .iter()
        .map(|(id, t)| format!("{id} {}\n", t.len()))
        .collect();
    let mut out = format!("{:<15}\n{index}", index.len()).into_bytes();
    for (_, text) in texts {
        out.extend_from_slice(text.as_bytes());
    }
    out
}

fn place(dir: &Path) -> Option<PathBuf> {
    Some(karo_text::layout::common_dir(dir)?.join(FILE))
}

// The texts of the objects `ids`: `git`'s alone where fewer than `many` are asked, else those the file holds and `git`'s of the rest. `files`
// is the listing asked of, whose texts alone the file goes on holding.
pub(super) fn texts(
    dir: &Path,
    ids: &[&str],
    files: &Files,
    many: usize,
    git: &dyn Fn(&[&str]) -> HashMap<String, Option<String>>,
) -> HashMap<String, Option<String>> {
    let Some(path) = place(dir).filter(|_| ids.len() >= many) else {
        return git(ids);
    };
    let store = Store::open(&path);
    let held = |id: &str| store.as_ref().and_then(|s| s.text(id));
    let mut out: HashMap<String, Option<String>> = HashMap::new();
    let mut lacking = Vec::new();
    for id in ids {
        match held(id) {
            Some(text) => _ = out.insert((*id).to_owned(), Some(text)),
            None => lacking.push(*id),
        }
    }
    if !lacking.is_empty() {
        out.extend(git(&lacking));
    }
    if lacking.len() >= many {
        let named: HashSet<&str> = files.values().map(String::as_str).collect();
        let of = |id| out.get(id).cloned().unwrap_or_else(|| held(id));
        let all: Vec<(&str, String)> = named
            .into_iter()
            .filter_map(|id| Some((id, of(id)?)))
            .collect();
        let made = path.parent().map_or(Ok(()), std::fs::create_dir_all);
        // one not written is git's to read again
        let _ = made.and_then(|()| karo_os::file_swap::put(&path, &written(&all)));
    }
    out
}

#[cfg(test)]
mod tests;
