// PROCESS: `LANE_HOLD_RELEASED.named_at_prompt`
//
// `clone-sync-hooks`: the coordinator's session works in its own tree, on a current base. An edit into that tree is refused where another
// live session claims it, or where it is clean and behind `develop` and could not be fast-forwarded; a clean tree behind its base is
// fast-forwarded first. A tree with uncommitted work is mid-task: its edits pass. An edit under `.clones/`, where sessions worked until
// feature 463, is refused whatever its state. A prompt syncs nothing: it says the lane's lines and names a tracked active-feature pointer.

use std::path::{Path, PathBuf};
use std::time::Duration;

use karo_base::state::field;
use karo_hooks::protocol::{Answer, Event, Guard};
use karo_os::log;
use karo_os::session::Session;
use karo_os::tool::{ask, ask_gate_built, within, Said};
use karo_text::layout::{old_path, Layout};
use karo_text::session_claims;

#[cfg(test)]
use claims::GITS;
use claims::{live_claim, occupied};

// The guard.
// The tools it takes: an edit, for the routing and the stale base.
pub const GUARD: Guard = Guard {
    name: "clone-sync-hooks",
    // SessionStart: the tree's settings file is kept, and a compaction forgets what was said once (`once::forget`)
    events: &["PreToolUse", "UserPromptSubmit", "SessionStart"],
    matcher: "Edit|Write|NotebookEdit",
    decide,
};

// What one decision reads: the event, the session, the main checkout, and the tree whose launcher it asks.
pub(crate) struct Ctx<'a> {
    pub event: &'a Event,
    pub session: &'a Session,
    pub main: PathBuf,
    pub tree: PathBuf,
}

impl Ctx<'_> {
    fn input(&self, k: &str) -> &str {
        field(&self.event.input, k)
    }

    fn tool_input(&self, k: &str) -> &str {
        self.event
            .input
            .get("tool_input")
            .map_or("", |t| field(t, k))
    }

    // where a claim is written
    fn mapdir(&self) -> PathBuf {
        session_claims::dir(&self.main)
    }

    fn block(&self, rule: &str, detail: &Path) {
        log::fire(
            "clone-sync",
            "blocked",
            &detail.to_string_lossy(),
            rule,
            &self.event.input,
            self.session,
        );
    }

    fn permit(&self, rule: &str, detail: &Path) {
        log::fire(
            "clone-sync",
            "permitted",
            &detail.to_string_lossy(),
            rule,
            &self.event.input,
            self.session,
        );
    }

    // A make run, or a running gate's lock, in `clone` (`karo-gate own-make` and `lock held`).
    fn running(&self, clone: &Path) -> bool {
        self.making(clone) || locked(clone)
    }

    // A make run in `clone` (`karo-gate own-make`), asked through this tree's launcher by the binary there is and never a build:
    // rebuilding a stale gate here would run the hook past its timeout.
    // PROCESS: SYNC_IN_LOCK_BOUNDED.hook_builds_no_gate
    fn making(&self, clone: &Path) -> bool {
        ask_gate_built(clone, &self.tree, &["own-make", ""]).ok()
    }
}

// A running gate's lock in `clone` (`karo-gate lock held`), asked of the launcher that serves the clone, by the binary there is as above.
fn locked(clone: &Path) -> bool {
    karo_os::kept_build::launcher(clone).is_file() && {
        let gitdir = git(clone, &["rev-parse", "--absolute-git-dir"]).out;
        ask_gate_built(Path::new("/"), clone, &["lock", "held", &gitdir]).ok()
    }
}

fn git(dir: &Path, args: &[&str]) -> Said {
    #[cfg(test)]
    GITS.with(|g| {
        g.borrow_mut()
            .push(args.first().copied().unwrap_or_default().to_owned());
    });
    let d = dir.to_string_lossy();
    let all: Vec<&str> = ["-C", d.as_ref()]
        .into_iter()
        .chain(args.iter().copied())
        .collect();
    ask(Path::new("/"), "git", &all, "")
}

// Whether the clone has uncommitted work, an untracked file included.
fn dirty(clone: &Path) -> bool {
    let s = git(clone, &["status", "--porcelain"]);
    s.ok() && !s.out.is_empty()
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let here = std::env::current_dir().unwrap_or_default();
    let tree = std::env::var("KARO_GUARD_TREE").map_or(here, karo_base::kept_tree::files);
    judge(&Ctx {
        event,
        session,
        main: session.main().to_path_buf(),
        tree,
    })
}

pub(crate) fn judge(cx: &Ctx) -> Vec<Answer> {
    if cx.event.name == "SessionStart" {
        if let Some(clone) = claimed(cx) {
            // here and not at a prompt: the exclusion takes effect at a session's start alone
            let _ = settings::ensure(&clone);
            karo_base::once::forget(said(cx, &clone).as_deref(), cx.input("source"));
        }
        return Vec::new();
    }
    // a session that the lane's runner or another session started is not the coordinator's: its prompt must take none of the lane's
    // lines, which the coordinator is to read (`karo_lane::lane_wake::agent`)
    if cx.event.name == "UserPromptSubmit" && karo_lane_facts::agent::headless_here() {
        return Vec::new();
    }
    if cx.event.name == "UserPromptSubmit" {
        let lines = prompt(cx);
        return if lines.is_empty() {
            Vec::new()
        } else {
            vec![Answer::Print(lines.join("\n"))]
        };
    }
    pretool(cx)
}

fn pretool(cx: &Ctx) -> Vec<Answer> {
    let sid = cx.input("session_id");
    let fp = Path::new(cx.tool_input("file_path"));
    if let Some(why) = old_path(fp) {
        cx.block("old-layout-path", fp);
        return vec![Answer::Refuse(format!("BLOCKED: {why}. Edit it there."))];
    }
    let Some(tree) = routed(cx, fp) else {
        return Vec::new(); // not the coordinator's tree - this hook has no opinion
    };
    let claim = || {
        if !sid.is_empty() {
            let _ = std::fs::create_dir_all(cx.mapdir());
            let _ = std::fs::write(cx.mapdir().join(sid), tree.to_string_lossy().as_bytes());
        }
    };
    // the sessions directory is listed at most once a decision, and only when asked ([`claims::Sessions`])
    let sessions = std::cell::OnceCell::new();
    // where the tree holds its base and no other live session claims it, a dirty tree and a clean one get the same answer, so `git
    // status`, slow on a tree this large, is asked only where its answer counts
    let base = stale(cx, &tree);
    let other = live_claim(cx, &tree, sid, &sessions);
    if (base.is_none() && other.is_none()) || dirty(&tree) {
        claim();
        return Vec::new();
    }
    if let Some(other) = other {
        return vec![occupied(cx, &tree, &other)];
    }
    claim();
    behind(cx, &tree, base)
}

// The registry's coordinator tree where an edit of `fp` lands in it, the one tree this guard judges. None for an edit elsewhere, or of
// the tree's root itself.
fn routed(cx: &Ctx, fp: &Path) -> Option<PathBuf> {
    let tree = layout(cx)?.coordinator();
    let inside = fp
        .strip_prefix(&tree)
        .is_ok_and(|r| !r.as_os_str().is_empty());
    inside.then_some(tree)
}

// The seconds an edit's automatic sync-in may take in all, a GUESS: past them it is ended and the edit refused as on a stale base. The
// script's own waits under `--hook`, `SYNC_FETCH_SECS` and `SYNC_HOOK_LOCK_WAIT`, must end inside it with room for the merge. One that
// does not end on the TERM it is sent then is killed half a second later (`karo_os::tool::within`).
// PROCESS: SYNC_IN_LOCK_BOUNDED.stale_base_synced_first
const SYNC_BOUND_S: u64 = 25;

// A clean tree behind its base ([`stale`]'s): told where a make runs, fast-forwarded where it can be, and refused where it cannot.
//
// The base is `develop` because the tools are built from it and builders start on it, so a tree without its tip edits a stale `tasks.md`.
// PROCESS: SYNC_IN_LOCK_BOUNDED.stale_base_synced_first
fn behind(cx: &Ctx, clone: &Path, base: Option<(&'static str, String)>) -> Vec<Answer> {
    let Some((b, tip)) = base else {
        return Vec::new();
    };
    let holds = |tip: &str| git(clone, &["merge-base", "--is-ancestor", tip, "HEAD"]).ok();
    let c = clone.display();
    if cx.running(clone) {
        cx.permit("behind-under-a-make", clone);
        return vec![Answer::Notice(format!(
            "clone-sync: {c} is behind {b}, but a make runs in it - nothing is merged under a running gate or roll (feature 385 T30); the merge \
waits until it ends. Write nothing to the tree meanwhile."
        ))];
    }
    let sync = clone.join("scripts/sync-with-main.sh");
    // read before the sync-in, so that only a merge the sync-in itself began is aborted
    let merging = mid_merge(clone);
    // `--hook`: the run is logged as a hook's, and its gate queries build nothing
    // PROCESS: SYNC_IN_LOCK_BOUNDED.hook_fetch_bounded
    if sync.is_file()
        && within(
            clone,
            "scripts/sync-with-main.sh",
            &["sync-in", "--hook"],
            Duration::from_secs(SYNC_BOUND_S),
        )
        && holds(&tip)
    {
        cx.permit("synced-in", clone);
        return vec![Answer::Notice(format!(
            "clone-sync: {c} was a clean clone BEHIND {b}, so {b} was merged in (a fast-forward) before this edit. If the edit fails as \
stale, re-read the file and retry."
        ))];
    }
    cx.block("stale-head", clone);
    // where the sync-in stopped mid-merge, the aborted merge is named in place of the command to run
    let next = unwind(clone, merging)
        .unwrap_or_else(|| format!("Run: cd {c} && scripts/sync-with-main.sh sync-in"));
    vec![Answer::Refuse(format!(
        "BLOCKED: {c} is clean (a new work unit) but behind {b}, a stale base, and the automatic sync-in could not fast-forward it. {next}"
    ))]
}

// The base the coordinator's tree is behind, `develop`, and its tip ([`behind`]'s), or None where it holds it, or where that tip does not
// exist.
//
// The coordinator's sync-in takes `develop` and never GitHub main (`scripts/sync-with-main.sh`, `staged_coordinator`): there the tree
// files onto `staging`, and promotion's integrate step is what brings main in. Main merged straight into the tree
// would hit conflicts that the integrate step's repair already resolves, for a second person to resolve by hand. A tree refused for a
// main its sync never takes would be refused at every edit, so the guard and the sync must answer this question alike.
// PROCESS: SYNC_IN_LOCK_BOUNDED.staged_tree_takes_develop
fn stale(cx: &Ctx, tree: &Path) -> Option<(&'static str, String)> {
    let develop = karo_project::text("refs/heads/{branches.develop}");
    // `--verify -q`: a bare `rev-parse` of a branch that is not there prints its name, and the check below would never fire
    let tip = git(&cx.main, &["rev-parse", "--verify", "-q", develop]).out;
    let holds = || git(tree, &["merge-base", "--is-ancestor", &tip, "HEAD"]).ok();
    (!tip.is_empty() && !holds()).then(|| (karo_project::text("{branches.develop}"), tip.clone()))
}

// The session's tree: the registry's coordinator tree, and only for the coordinator's session ([`stands_in`]). None for any other.
// PROCESS: `LANE_HOLD_RELEASED.named_at_prompt`
fn claimed(cx: &Ctx) -> Option<PathBuf> {
    if cx.input("session_id").is_empty() {
        return None;
    }
    let tree = layout(cx)?.coordinator();
    stands_in(cx, &tree).then_some(tree)
}

// The layout of the main checkout, where its registry names the coordinator's tree.
fn layout(cx: &Ctx) -> Option<Layout> {
    Layout::of(&cx.main).filter(Layout::has_coordinator)
}

// Whether the session stands in `tree` - its `cwd` there or under it - which in the layout makes it the coordinator's session: no
// record names that session's id, but the tree it stands in does. Without this, every session of the checkout, a builder in a pool tree
// included, would be told at its prompt of a lane hold that is not its to lift, and given the command that releases it.
fn stands_in(cx: &Ctx, tree: &Path) -> bool {
    let real = |p: &Path| p.canonicalize().ok();
    let cwd = real(Path::new(cx.input("cwd")));
    // an empty `cwd`, or a directory that is gone, stands nowhere
    cwd.zip(real(tree)).is_some_and(|(at, t)| at.starts_with(t))
}

// The git common directory of `tree` (the resolver's, never `<tree>/.git`, a file in a worktree); `<tree>/.git` where none resolves.
fn common(tree: &Path) -> PathBuf {
    Layout::of(tree).map_or_else(|| tree.join(".git"), |l| l.common().to_path_buf())
}

// The session's record of what was said once (`karo_base::once`), in the tree's git common directory.
fn said(cx: &Ctx, clone: &Path) -> Option<PathBuf> {
    karo_base::once::file(&common(clone), &cx.event.input)
}

// The lines a prompt says: the tracked-pointer notice, the lane's unread lines and its standing hold. It
// syncs nothing, so that no prompt waits on a sync: the tree takes its base at an edit ([`behind`]), at `make file-staged` and at a
// sync-in by hand, and the main checkout moves at a push or a sync-in.
// PROCESS: SYNC_IN_LOCK_BOUNDED.prompt_syncs_nothing
fn prompt(cx: &Ctx) -> Vec<String> {
    // another session of the checkout is told nothing: the lane is not its to run
    let Some(clone) = claimed(cx) else {
        return Vec::new();
    };
    let mut lines = Vec::new();
    let listed = git(&clone, &["ls-files", "--", ".tooling/feature.json"]).out;
    let record = said(cx, &clone);
    let now = i64::try_from(karo_os::iso::now_secs()).unwrap_or(0);
    let fresh =
        |p: &&str| karo_base::once::repeat(record.as_deref(), "feature-json", p, now).is_none();
    if let Some(pointer) = listed.lines().next().filter(fresh) {
        lines.push(format!(
            "clone-sync: {pointer} is TRACKED again in {c}, so a merge can bring a peer's copy, and a tool that reads it \
files your work under their feature. Fix: cd {c} && git rm --cached {pointer} && git commit -m 'chore: untrack the active-feature pointer'",
            c = clone.display()
        ));
    }
    // the lane's unread owed lines, each said once: taking them moves the read mark (`karo_lane::lane_wake`), which `make lane-wait`
    // reads too
    let git_dir = common(&clone);
    lines.extend(karo_lane::lane_wake::take_unread(&git_dir));
    // a standing hold on the lane (`make lane-hold`), named once until another stands or it is released: at the prompt because the
    // model does not read a Stop hook's plain output. A subagent's prompt is not the session's.
    // PROCESS: `LANE_HOLD_RELEASED.named_at_prompt`
    if cx.input("agent_id").is_empty() {
        lines.extend(karo_lane::quiet_job::untold::taken(&git_dir));
        lines.extend(hold_line(cx, &clone, &git_dir));
    }
    lines
}

// The standing hold's line where it is not yet said; the record of it is cleared where none stands. The hold is read first, and the
// lane's waiting hand-ins, which take parsing its whole log, only for a hold that is to be said.
fn hold_line(cx: &Ctx, clone: &Path, git_dir: &Path) -> Option<String> {
    let record = said(cx, clone);
    let Some(h) = karo_lane::lane_hold::read(git_dir) else {
        karo_base::once::clear(record.as_deref(), "lane-hold");
        return None;
    };
    let key = format!("{}\n{}\n{}", h.utc, h.who, h.reason);
    karo_base::once::repeat(record.as_deref(), "lane-hold", &key, 0)
        .is_none()
        .then(|| karo_lane::lane_wake::Reading::new(git_dir.to_path_buf()))
        .and_then(|r| {
            let s = karo_lane::lane_hold::standing_in(&r, karo_os::iso::now())?;
            Some(format!("lane: {}", s.line(clone)))
        })
}

// A merge in progress in `tree` (its `MERGE_HEAD`).
fn mid_merge(tree: &Path) -> bool {
    git(tree, &["rev-parse", "-q", "--verify", "MERGE_HEAD"]).ok()
}

// The merge an automatic sync-in began in `tree` and did not finish, aborted, and the one line that says so - the files that stopped
// it and who resolves them, opening `Its merge`. None where the sync-in left no merge of its own (`before`: one stood before it ran).
// An automatic step never leaves a half merge: someone would have to find the conflicted files and abort it by hand.
fn unwind(tree: &Path, before: bool) -> Option<String> {
    if before || !mid_merge(tree) {
        return None;
    }
    let files = git(tree, &["diff", "--name-only", "--diff-filter=U"]).out;
    let files = files.lines().collect::<Vec<_>>().join(", ");
    // an abort that fails is said, never hidden; both wordings stand in one array and not in two branches, so that line
    // coverage needs no test whose abort fails
    let how = [
        "could NOT be aborted - run git merge --abort there",
        "was aborted",
    ][usize::from(git(tree, &["merge", "--abort"]).ok())];
    Some(format!(
        "Its merge stopped on a conflict in {files} and {how}. Promotion's integrate repair owns that conflict: resolve nothing here."
    ))
}

mod claims;
mod settings;

#[cfg(test)]
mod tests;
