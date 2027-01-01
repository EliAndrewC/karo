// A REPOSITORY'S OBJECTS READ BY ONE GIT A READING. A ranking reads the spec files of `staging` and `develop` some 45 times, a few objects
// each, and every read started a `git cat-file --batch` of its own: over a third of the 120 processes of one `make builder-next` (S1790,
// 2026-12-25). So while a [`crate::ref_tips::Reading`] stands on a thread, the first read of a directory starts one, which answers the later
// ones too. It ends with the outermost reading; outside one each read starts its own, so no long-lived process keeps a git,
// and what ids hold is answered from what was read before ([`crate::known`]).
//
// What it answers is as fresh as a new git's: it looks each name up when asked, and an object it has not seen is looked for again on disk.

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{self, BufReader, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

// The bytes of names written before their replies are read. The smallest pipe Linux gives holds a page, so git can always take this much
// while it waits on us to read, and neither waits on the other.
// PROCESS: NONE
const AT_ONCE: usize = 4096;

thread_local! {
    // The gits kept, by the directory each runs in.
    static OPEN: RefCell<HashMap<PathBuf, Session>> = RefCell::default();
}

struct Session {
    child: Child,
    // None once it is being ended.
    asks: Option<ChildStdin>,
    replies: BufReader<ChildStdout>,
}

impl Drop for Session {
    // The end of its input ends git, which is waited for, so that no reading leaves a process behind.
    fn drop(&mut self) {
        drop(self.asks.take());
        // a git with a reply unread would wait on its reader
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn command(dir: &Path) -> Command {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(dir).args(["cat-file", "--batch"]);
    cmd
}

impl Session {
    fn start(dir: &Path) -> io::Result<Self> {
        let mut cmd = command(dir);
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut child = crate::spawn::spawn(&mut cmd)?;
        let (asks, replies) = (child.stdin.take(), child.stdout.take());
        let replies = replies
            .map(BufReader::new)
            .ok_or(io::ErrorKind::BrokenPipe)?;
        Ok(Self {
            child,
            asks,
            replies,
        })
    }

    // Git's replies to `names`, one a line, as `git cat-file --batch` prints them.
    fn ask(&mut self, names: &str) -> io::Result<Vec<u8>> {
        let mut out = Vec::new();
        let mut rest = names;
        while !rest.is_empty() {
            let room = rest.len().min(AT_ONCE);
            // whole names; one longer than a page is written alone
            let ends = |b: &u8| *b == b'\n';
            let end = rest.as_bytes()[..room]
                .iter()
                .rposition(ends)
                .or_else(|| rest.bytes().position(|b| ends(&b)))
                .map_or(rest.len(), |i| i + 1);
            let (some, later) = rest.split_at(end);
            let asks = self.asks.as_mut().ok_or(io::ErrorKind::BrokenPipe)?;
            asks.write_all(some.as_bytes())?;
            for _ in some.lines() {
                self.reply(&mut out)?;
            }
            rest = later;
        }
        Ok(out)
    }

    // One reply, onto `out`: its head, and the body where the head gives a size (`<oid> <type> <size>`, else `<name> missing`).
    fn reply(&mut self, out: &mut Vec<u8>) -> io::Result<()> {
        reply(&mut self.replies, out)
    }
}

// [`Session::reply`], from `replies`.
fn reply(replies: &mut impl io::BufRead, out: &mut Vec<u8>) -> io::Result<()> {
    let from = out.len();
    if replies.read_until(b'\n', out)? == 0 {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    let head = String::from_utf8_lossy(&out[from..]);
    let size = head.trim_end().rsplit(' ').next().unwrap_or_default();
    if let Ok(size) = size.parse::<u64>() {
        // the body and the line end after it
        if replies.take(size + 1).read_to_end(out)? as u64 <= size {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
    }
    Ok(())
}

// What `git cat-file --batch` under `dir` prints for `names`, a name a line, each line ended; none where git could not be asked.
#[must_use]
pub fn batch(dir: &Path, names: String) -> Option<Vec<u8>> {
    if !crate::ref_tips::standing() {
        return alone(dir, names);
    }
    if let Some(given) = crate::spawn::given(&command(dir), &names) {
        return given.status.success().then_some(given.stdout);
    }
    // a kept git that fails is ended, and a new one asked, as if none had been kept
    kept(dir, &names).or_else(|| alone(dir, names))
}

// The id the object `name` has, by its reply's head (`<oid> <type> <size>`, else `<name> missing`), so that where a git is kept none is
// started. None of an empty one too: a git in memory says no more of a folder than that it is one.
#[must_use]
pub fn id(dir: &Path, name: &str) -> Option<String> {
    let said = batch(dir, format!("{name}\n"))?;
    head(&said).filter(|h| h.1 > 0).map(|h| h.0)
}

// A reply's head, as the object's id and size, with what follows it.
fn head(said: &[u8]) -> Option<(String, usize, &[u8])> {
    let end = said.iter().position(|b| *b == b'\n')?;
    let head = String::from_utf8_lossy(&said[..end]);
    let mut words = head.rsplit(' ');
    let size = words.next()?.parse().ok()?;
    Some((words.nth(1)?.to_owned(), size, &said[end + 1..]))
}

// What stands in the folders `homes` (each ending in `/`) of `commit`, in the words of `git ls-tree <commit> <homes>`, a line each, read from
// the folders' own objects by one ask: `git ls-tree` is a program for each asker. None where one of them is not there, is no folder, or is
// said to hold nothing ([`id`]).
#[must_use]
pub fn listed(dir: &Path, commit: &str, homes: &[String]) -> Option<String> {
    let names = homes
        .iter()
        .map(|h| format!("{commit}:{}\n", h.trim_end_matches('/')));
    let said = batch(dir, names.collect())?;
    let (mut rest, mut lines) = (&said[..], String::new());
    for home in homes {
        let (id, size, from) = head(rest).filter(|h| h.1 > 0)?;
        let mut body = from.get(..size)?;
        rest = from.get(size + 1..)?;
        // each entry: `<mode> <name>`, a zero byte, and the id's own bytes
        while !body.is_empty() {
            let end = body.iter().position(|b| *b == 0)?;
            let told = String::from_utf8_lossy(&body[..end]);
            let (mode, name) = told.split_once(' ')?;
            let after = end + 1 + id.len() / 2;
            let hex: String = body
                .get(end + 1..after)?
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            let kind = if mode == "40000" { "tree" } else { "blob" };
            lines += &format!("{mode:0>6} {kind} {hex}\t{home}{name}\n");
            body = &body[after..];
        }
    }
    Some(lines)
}

// [`batch`] of a git started for these names alone.
fn alone(dir: &Path, names: String) -> Option<Vec<u8>> {
    let mut cmd = command(dir);
    if let Some(given) = crate::spawn::given(&cmd, &names) {
        return given.status.success().then_some(given.stdout);
    }
    let asked = crate::known::of_objects(&cmd, &names);
    let before = |asked| crate::known::kept(asked, &names);
    if let Some(kept) = asked.as_ref().and_then(before) {
        return Some(kept.stdout);
    }
    let done = crate::spawn::fed_started(&mut cmd, names.clone()).ok()?;
    let stood = crate::known::of_objects(&cmd, &names) == asked;
    if let Some(asked) = asked.filter(|_| stood) {
        crate::known::keep(asked, &names, &done);
    }
    done.status.success().then_some(done.stdout)
}

// [`batch`] of the git kept for `dir`, started where there is none.
fn kept(dir: &Path, names: &str) -> Option<Vec<u8>> {
    OPEN.with_borrow_mut(|open| {
        let mut git = match open.remove(dir) {
            Some(git) => git,
            None => Session::start(dir).ok()?,
        };
        let said = git.ask(names).ok()?;
        open.insert(dir.to_path_buf(), git);
        Some(said)
    })
}

// Every git kept on this thread ended: the outermost reading's end.
pub(crate) fn end() {
    OPEN.with_borrow_mut(HashMap::clear);
}

#[cfg(test)]
mod tests;
