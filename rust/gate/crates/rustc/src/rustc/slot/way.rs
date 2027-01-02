// PROCESS: COMPILER_PLACES_SHARED.grown_place_given_back
// A GROWN PLACE GIVEN BACK BETWEEN TWO CRATES (S2124). Cargo keeps every token it has read while it has a crate ready, and nothing takes a
// byte back from it. So a build of 32 crates kept all it had grown by for its whole length, and a build of one crate that came after
// it waited minutes for its first (921 s and 553 s on 2026-12-31, with 13 places).
//
// What can wait is the compile. While a call waits for its first token, or while any build holds a token past the count a lowered
// memory limit leaves (S2244), the broker of a build that has grown lays a mark beside its fifo (`<fifo>.yield`). The next compile cargo starts goes through the wrapper (`shared.rs`' `one-path.sh`; the tool refresh's `rustc-yield`),
// which takes the mark away and reads `<fifo>.go`; one compile alone can take it. The broker sees the mark gone, frees that token, and
// writes `<fifo>.go` a line once it has one again: a byte cargo returned, or a token it grew by, before cargo is offered any.
//
// EVERY BUILD THAT ONLY COMPILES HAS A WRAPPER: where the compiler cache gives it none (a coverage build, a tree no task holds), it has one
// that gives way and does no more ([`wrapper`], given as `slot.rs` joins it to the pool; the shell's tool builds have the same file). A call
// that runs tests too has none, which they would read as theirs.
//
// IT CANNOT STAND STILL: a build's first token is never given back, so one compile of it always runs. Cargo returns a byte for each that
// ends with none ready after it, and that byte is the waiting compile's. A broker that is gone leaves `<fifo>.go` at its end, and the
// compile goes on. `build-slot-pool.sh`'s broker does the same.

use std::fs::File;
use std::io::Write as _;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

// The mark's end after the fifo's name, and the line's; the wrappers name the same.
const YIELD: &str = "yield";
const GO: &str = "go";
// How long after one token given back the next is asked for (GUESS: two of a waiter's looks, so that it has taken the first).
// PROCESS: GUESS
const APART: Duration = Duration::from_secs(1);

// The wrapper that gives way alone, and its name beside the tokens.
const ALONE: &str = include_str!("../../../../../../../scripts/hooks/lib/rustc-gives-way.sh");
pub(in crate::rustc) const WRAPPER: &str = "rustc-gives-way.sh";

// [`ALONE`] in the tokens' directory `dir`, for every tree, written there where it is not; none where it cannot be. It is moved into place
// whole, since another build may be running it.
pub(in crate::rustc) fn wrapper(dir: &Path) -> Option<PathBuf> {
    let at = dir.join(WRAPPER);
    if std::fs::read_to_string(&at).ok().as_deref() != Some(ALONE) {
        let new = dir.join(format!("{WRAPPER}.{}", std::process::id()));
        std::fs::write(&new, ALONE).ok()?;
        std::fs::set_permissions(&new, std::fs::Permissions::from_mode(0o755)).ok()?;
        std::fs::rename(&new, &at).ok()?;
    }
    Some(at)
}

pub(in crate::rustc) struct Way {
    mark: PathBuf,
    go: (PathBuf, File),
    asked: bool,
    next: Duration,
    // The compiles that gave their token back and wait for another; and how many ever did.
    waiting: usize,
    gave: usize,
}

impl Way {
    // The way of the build whose fifo is `fifo`; none where its own cannot be made, and then nothing is given back.
    pub(in crate::rustc) fn new(fifo: &Path) -> Option<Self> {
        let go = fifo.with_extension(GO);
        Some(Self {
            mark: fifo.with_extension(YIELD),
            go: (go.clone(), super::pool::made(&go)?),
            asked: false,
            next: Duration::ZERO,
            waiting: 0,
            gave: 0,
        })
    }

    pub(in crate::rustc) const fn gave(&self) -> usize {
        self.gave
    }

    pub(super) const fn waits(&self) -> bool {
        self.waiting > 0
    }

    // Whether a compile took the mark since the last look. The mark is laid while a token is `wanted`, and taken up again after.
    pub(super) fn taken(&mut self, wanted: bool, now: Duration) -> bool {
        if self.asked {
            if !self.mark.exists() {
                self.asked = false;
                return true;
            }
            // one a compile takes at this instant is still asked for, and seen gone at the next look
            self.asked = wanted || std::fs::remove_file(&self.mark).is_err();
        } else if wanted && now >= self.next {
            self.asked = std::fs::write(&self.mark, "").is_ok();
        }
        false
    }

    // The compile that took the mark waits, its token given back.
    pub(super) fn given(&mut self, now: Duration) {
        self.waiting += 1;
        self.gave += 1;
        self.next = now + APART;
    }

    // One compile told to go on.
    pub(super) fn go(&mut self) {
        let _ = self.go.1.write_all(b"\n");
        self.waiting = self.waiting.saturating_sub(1);
    }

    // Of `back` tokens cargo returned, how many went to compiles that wait.
    pub(super) fn passed_on(&mut self, back: usize) -> usize {
        let n = back.min(self.waiting);
        (0..n).for_each(|_| self.go());
        n
    }
}

impl Drop for Way {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.mark);
        let _ = std::fs::remove_file(&self.go.0);
    }
}
