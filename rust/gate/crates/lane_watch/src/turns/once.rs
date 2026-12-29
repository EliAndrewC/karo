// One record counted once, however many transcripts hold it. Claude Code keeps a session's transcript in a folder named for the project's
// path and names it by its id, so on 2026-12-29, when that path was renamed, the session went on in a copy in a second folder, and each count read both (S2928).

use std::collections::HashSet;
use std::io::{BufRead as _, BufReader, Read as _};
use std::path::Path;

// The id of a transcript's line, read without parsing it; none for a line that is no message. The last on it, since a record's own stands
// after its content: so it was in each of the 89,615 records of the session's transcript that have one (2026-12-29).
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
pub(super) fn uuid(line: &[u8]) -> Option<String> {
    let line = String::from_utf8_lossy(line);
    let (_, rest) = line.rsplit_once("\"uuid\":\"")?;
    rest.split_once('"').map(|(id, _)| id.to_owned())
}

// Adds to `seen` the ids of the records in the first `to` bytes of `transcript`.
pub(super) fn records(
    transcript: &Path,
    to: u64,
    seen: &mut HashSet<String>,
) -> std::io::Result<()> {
    let read = BufReader::new(std::fs::File::open(transcript)?.take(to));
    for line in read.split(b'\n') {
        seen.extend(uuid(&line?));
    }
    Ok(())
}
