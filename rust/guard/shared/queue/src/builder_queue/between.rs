// AN ANSWER KEPT FROM ONE PROCESS TO THE NEXT, by what it was read from. A `make builder-next` ends with its ranking, so each one composed
// every feature's texts again and read what thousands of finished tasks waited on, though no object of theirs had moved (S3802, 2027-01-02).
//
// WHAT TELLS IT STALE: the stamp, which names every object read ([`karo_records::features::spec_dir::stamp`]), and the program's own file,
// since another build may read the same objects another way. Nothing else may go into an answer kept here: no log, no clock, no branch.
//
// ONE FILE A QUESTION, under the git common directory, replaced whole by the next answer, so the files are as many as the questions. One that
// does not read, or cannot be written, costs the reading it would have saved.

use std::path::{Path, PathBuf};

// The folder, under the git common directory.
pub const DIR: &str = "karo-cache/ranked";

// Where one answer is kept, and the line that says what it was read from.
pub struct Place {
    file: PathBuf,
    of: String,
}

// The place of the answer `what`, read from what `stamp` names. None without a stamp, and in the lane's runner, which keeps its answers in
// memory ([`super::lasting`]).
#[must_use]
pub fn place(common: &Path, what: &str, stamp: Option<&str>) -> Option<Place> {
    let stamp = stamp.filter(|_| !super::lasting::held())?;
    let exe = std::env::current_exe().ok()?;
    let program = exe.file_name()?.to_string_lossy().into_owned();
    let build = super::policy::kept::stat(&exe)?;
    Some(Place {
        file: common.join(DIR).join(format!("{program}-{what}")),
        of: format!("{build:?} {}", mark(stamp)),
    })
}

// `stamp` in short.
#[must_use]
pub fn mark(stamp: &str) -> String {
    karo_os::sha1::hex(stamp.as_bytes())
}

impl Place {
    // The answer kept of this very reading by this very build.
    #[must_use]
    pub fn read<T: serde::de::DeserializeOwned>(&self) -> Option<T> {
        let text = std::fs::read_to_string(&self.file).ok()?;
        let (of, answer) = text.split_once('\n')?;
        (of == self.of).then(|| serde_json::from_str(answer).ok())?
    }

    // `answer` kept in place of the last.
    pub fn put<T: serde::Serialize>(&self, answer: &T) {
        let text = serde_json::to_string(answer).unwrap_or_default();
        let made = self.file.parent().map_or(Ok(()), std::fs::create_dir_all);
        let text = format!("{}\n{text}", self.of);
        // one not written is read again the next time
        let _ = made.and_then(|()| karo_os::file_swap::put(&self.file, text.as_bytes()));
    }
}

// The answer kept at `place`, else `read`'s, kept there where git answered each of its readings.
pub fn kept<T: serde::Serialize + serde::de::DeserializeOwned>(
    place: Option<Place>,
    read: impl FnOnce() -> T,
) -> T {
    let Some(place) = place else {
        return read();
    };
    place.read().unwrap_or_else(|| {
        let (answer, whole) = karo_records::features::spec_dir::answered(read);
        if whole {
            place.put(&answer);
        }
        answer
    })
}

#[cfg(test)]
mod tests;
