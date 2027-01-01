// The work made the scratch commit and placed on the base, and a resume of a hand-in that stopped.

use super::*;
use karo_gate_task_tree::builder_tree::task_branch;

// Why the tree's work may not be handed in as it stands, its scratch commit not yet made.
pub(super) fn unready(
    f: &Found,
    (tree, kept): (&Path, Option<&str>),
) -> Result<Option<String>, String> {
    // the work was read whole as it was kept, and the tree is not looked at again to judge it
    let read = kept.map(|sha| kept_work::tree_of(tree, Some(sha)));
    by_reading(tree, read.transpose()?.as_deref(), || {
        if let Some(why) = f.halted() {
            return Ok(Some(why));
        }
        // every refusal at once: one told alone costs its mend, its checks and another hand-in before the next is heard
        let asked = [
            f.unready(),
            missed_by::refused(f, tree),
            confirmed::refused(tree, kept)?,
        ];
        let mut all: String = asked.into_iter().flatten().collect();
        // what the tick would refuse after the work is applied is told with them, and alone refuses nothing here
        if !all.is_empty() {
            all += &foreseen::tick(f, tree).concat();
        }
        Ok((!all.is_empty()).then_some(all))
    })
}

// `f` run with `read`, git's tree of all that `tree` holds, in place of each look at its files: a `git status` or a `git diff` against the
// work tree looks at some 47,000 of them, and a hand-in asked one or the other 18 times. For a step that writes nothing in the tree
// before it reads; none read leaves each look as it was.
pub(super) fn by_reading<T>(tree: &Path, read: Option<&str>, f: impl FnOnce() -> T) -> T {
    match read {
        Some(read) => karo_base::untracked::given(&format!("{read} {}", tree.display()), f),
        None => f(),
    }
}

// Steps 3 and 4: the tree's work, uncommitted on its HEAD, committed as the scratch commit and placed on `hand.base`. A resume
// whose base moved comes through here again, its HEAD the base it stopped on and its work as the builder resolved it. `work` is the commit the
// run began by keeping the work in, none where that is not all of it.
pub(super) fn scratched(
    hand: &mut Hand,
    first: FirstPass,
    work: Option<&str>,
) -> Result<Reply, String> {
    let f = hand.f;
    let began = karo_os::cpu::began();
    if hand.rows.is_none() && hand.reading.is_none() {
        hand.reading = Some(rows::begun(&hand.tree, hand.named.home));
    }
    io(std::fs::create_dir_all(&hand.files))?;
    let message = hand.file("message");
    io(std::fs::write(&message, f.message()))?;
    let made = match kept_scratch(&hand.tree, work) {
        Ok(Some(sha)) => Ok(sha),
        Err(why) => Err(why),
        Ok(None) => {
            staging::all(&hand.tree)?;
            scratch_commit(&hand.tree, &message.to_string_lossy())
        }
    };
    hand.sha = match made {
        Ok(sha) => sha,
        Err(why) => {
            must(&hand.tree, &["reset", "-q"])?;
            let _ = std::fs::remove_dir_all(&hand.files);
            return Ok(said(format!("hand-in: git commit failed in {} - nothing committed, nothing left staged, the tree still held:\n{why}\n", hand.tree.display()), 1));
        }
    };
    if hand.held.is_empty() {
        hand.held.clone_from(&hand.sha);
    }
    f.part("scratch", began);
    // the tree still holds what its builder last built: the times its sources have are kept across the checkouts from here on
    if let Some(cache) = hand.cache() {
        built_times::note(&hand.tree, &cache, &hand.sha);
    }
    // a step that fails past the scratch commit undoes it: left on HEAD with no ref (a hook of the repository can veto the ref),
    // the next run could find nothing to commit, since not every tree's commits are folded back into the work (`since_base.rs`)
    let applied = placed(hand);
    staged::stopped(f, &applied);
    let unverified = !matches!(applied, Ok(Applied::Verified { .. }));
    stepped(f, "apply", began, i32::from(unverified));
    match applied {
        Ok(applied) => outcome(hand, applied, first),
        Err(why) => {
            let late = late_edit(hand);
            hand.undo()?;
            Err(format!(
                "{why} - the work is back in the tree uncommitted, on its old base{late}"
            ))
        }
    }
}

// An edit made since the work was kept is what a checkout refuses to write over, and the way back would drop it: it is kept as a commit,
// and this says where. Once HEAD has moved to the base, what differs is the half-made apply and no edit, and the kept work stands as it is.
fn late_edit(hand: &Hand) -> String {
    let at_work = must(&hand.tree, &["rev-parse", "HEAD"]).is_ok_and(|head| head == hand.sha);
    if at_work && matches!(kept_work::keep(hand.f), Ok(Some(_))) {
        let at = format!("{}{}", kept_work::WORK, hand.key);
        return format!(", and an edit made while this ran stands in {at}");
    }
    String::new()
}

// The commit `work` that the run began by keeping the work in made the scratch commit: HEAD moved to it, and the index it was written
// from made the tree's own. None where there is no such commit, it holds no change, or its index is gone; the tree is then staged and
// committed ([`scratch_commit`]). The tree is not looked at again. What is written in it after the work was kept is in neither: it stands
// uncommitted and is staged with the rest once the work is applied, as an edit made after the staging always was.
fn kept_scratch(tree: &Path, work: Option<&str>) -> Result<Option<String>, String> {
    let Some(sha) = work else {
        return Ok(None);
    };
    let of = |rev: &str| must(tree, &["rev-parse", &format!("{rev}^{{tree}}")]);
    if of(sha)? == of("HEAD")? || !kept_work::staged(tree) {
        return Ok(None);
    }
    task_branch::left(tree);
    must(tree, &["update-ref", "--no-deref", "HEAD", sha])?;
    Ok(Some(sha.to_owned()))
}

// What stands staged in `tree` committed on its HEAD with the message at `message`, and HEAD moved to it: the commit. `git commit` and a
// checkout that detaches would each look at every file of the tree again, which the staging has just done. HEAD is moved alone, off the
// task branch it may stand on, so that the branch moves only by the hand-in's own commit. No hook runs: the commit is thrown away, and its
// files are formatted once, at the commit that stays.
pub(super) fn scratch_commit(tree: &Path, message: &str) -> Result<String, String> {
    let files = must(tree, &["write-tree"])?;
    if files == must(tree, &["rev-parse", "HEAD^{tree}"])? {
        return Err("nothing to commit, the tree holds no change".to_owned());
    }
    let sha = must(tree, &["commit-tree", &files, "-p", "HEAD", "-F", message])?;
    task_branch::left(tree);
    must(tree, &["update-ref", "--no-deref", "HEAD", &sha])?;
    Ok(sha)
}

// The scratch refs and the base file written, and the scratch commit, where the tree stands, applied onto the base.
pub(super) fn placed(hand: &Hand) -> Result<Applied, String> {
    let began = karo_os::cpu::began();
    confirmed::applied(hand);
    for task in hand.f.tasks() {
        let name = scratch_ref(hand.f.feature(), task);
        must(&hand.tree, &["update-ref", &name, &hand.sha])?;
    }
    io(std::fs::write(hand.file("held"), &hand.held))?;
    io(std::fs::write(hand.file("base"), &hand.base))?;
    hand.f.part("detach", began);
    let began = karo_os::cpu::began();
    let applied = apply_onto(&hand.tree, &hand.sha, &hand.base, false);
    // the staging that follows an apply opens with a `git status`, which takes the times given back into the index
    if let Some(cache) = hand.cache() {
        built_times::given_back(&hand.tree, &cache);
    }
    hand.f.part("pick", began);
    applied
}

// What a resume's reading of its stop came to: refused, or its work's apply as it stands now.
pub(super) enum Resumed {
    Refused(Reply),
    Ended(Applied),
}

// Step 5's reading of the stop: the base file and HEAD, the paths still unmerged resolved by their rules, the work's end asked
// again. `work` is the commit this run kept the work in, none where a path stood unmerged.
pub(super) fn resumed(
    hand: &mut Hand,
    scratch: &str,
    work: Option<&str>,
) -> Result<Resumed, String> {
    let base = std::fs::read_to_string(hand.file("base")).unwrap_or_default();
    // a stop may hold no held file: the scratch commit that stands is then taken for the first
    let held_text = std::fs::read_to_string(hand.file("held")).ok();
    hand.held = held_text
        .filter(|h| !h.is_empty())
        .unwrap_or_else(|| hand.sha.clone());
    let head = must(&hand.tree, &["rev-parse", "HEAD"])?;
    if base.is_empty() || head != base {
        return Ok(Resumed::Refused(said(format!("hand-in: refused - nothing done: {scratch} stands (a hand-in's scratch commit, {}), but this tree did not leave it or is no longer on its base - its work is kept there: take what you need of it (`git show {scratch}`), then `git update-ref -d {scratch}` and run this again\n", Hand::short(&hand.sha)), 2)));
    }
    hand.base = base;
    // the work as it was applied, in the features' new layout where the base has it; `hand.sha` stays the builder's
    let laid = relaid::onto(&hand.tree, &hand.sha, "HEAD")?;
    let unmerged = index_paths(&hand.tree)?.0;
    let mut kept = lines(&std::fs::read_to_string(hand.file("resolved")).unwrap_or_default());
    if !unmerged.is_empty() {
        match resolve_all(&hand.tree, &unmerged, &laid, Form::NoCommit)? {
            Err(stops) => return Ok(Resumed::Ended(Applied::Conflict(stops))),
            Ok(paths) => kept.extend(paths),
        }
    }
    // each decision's list the work changed, written from the tree as resolved and not compared with the work's own
    // where no rule above wrote, the tree is still as it was read when this run kept the work
    let read = work.map(|sha| kept_work::tree_of(&hand.tree, Some(sha)));
    let anew = || super::super::carry::anew(&hand.tree, &laid);
    kept.extend(by_reading(&hand.tree, read.transpose()?.as_deref(), anew)?);
    // each file whose change its resolver moved into another and named, held as a rule-resolved one
    kept.extend(relocated::named(&hand.tree, &laid, hand.named.moved)?);
    // each file of the work the round arbiter's ruling names as dropped, its change being the base's already
    let homes = waived::homes(hand.f);
    kept.extend(waived::named(&hand.tree, &laid, &homes, hand.named.ruled)?);
    kept.extend(reverted::named(&hand.tree, &laid, hand.named.reverted)?);
    let end = ended(verified(&hand.tree, &laid, &kept)?, kept);
    Ok(Resumed::Ended(end))
}

// Step 5: a standing hand-in resumed in the tree that left it, `work` the commit this run began by keeping it in. There is none where a
// path stood unmerged ([`kept_work::keep`]), and only such paths are written by the rules here, so one that stands holds the work as resolved.
pub(super) fn resume(
    hand: &mut Hand,
    scratch: &str,
    first: FirstPass,
    work: Option<&str>,
) -> Result<Reply, String> {
    let began = karo_os::cpu::began();
    // read before the rules resolve what they can: what they write is no edit of the builder's
    // work only brought onto `staging` is not handed in: it is compiled after, and the hand-in asks its green then
    let untested = if hand.named.bring {
        hand.spared = confirmed::settled(hand, work)?;
        None
    } else {
        confirmed::edited(hand, work)?
    };
    let read = resumed(hand, scratch, work);
    let code = match &read {
        Ok(Resumed::Refused(r)) => r.code,
        Ok(Resumed::Ended(Applied::Verified { .. })) => 0,
        _ => 1,
    };
    stepped(hand.f, "resume", began, code);
    let end = match read? {
        Resumed::Refused(reply) => return Ok(reply),
        Resumed::Ended(end) => end,
    };
    if !matches!(end, Applied::Verified { .. }) {
        return outcome(hand, end, first);
    }
    let unsaid = || hand.f.guard_unsaid().filter(|_| !hand.named.bring);
    if let Some(why) = untested.or_else(unsaid) {
        return Ok(said(why, 2));
    }
    // the work stands resolved and verified on the base this hand-in stopped on, and a commit there is stale on arrival where the
    // base moved while the builder resolved.
    let now = match base_now(hand.f, &hand.tree)? {
        Ok(now) => now,
        Err(refusal) => return Ok(refusal),
    };
    // a work the old base already holds whole has nothing to move: `committed` says so
    if now == hand.base || must(&hand.tree, &["status", "--porcelain"])?.is_empty() {
        return outcome(hand, end, first);
    }
    let moved = format!("hand-in: the base moved since this hand-in stopped ({} -> {}): the work as it stands resolved is applied again onto the base as it is now, and only what is new there is left to resolve\n", Hand::short(&hand.base), Hand::short(&now));
    // the stop's refs and files go, and the tree is as a fresh hand-in finds one: its HEAD the old base, the resolved work uncommitted
    hand.spent()?;
    hand.base = now;
    let mut reply = scratched(hand, first, work)?;
    let told = if reply.code == 0 {
        &mut reply.stdout
    } else {
        &mut reply.stderr
    };
    told.insert_str(0, &moved);
    Ok(reply)
}

// What an apply (or a resume's end) came to ([`ended_at`]), what a stop leaves in the tree kept for its resume (`confirmed.rs`).
pub(super) fn outcome(
    hand: &mut Hand,
    applied: Applied,
    first: FirstPass,
) -> Result<Reply, String> {
    let done = ended_at(hand, applied, first)?;
    if done.code != 0 {
        confirmed::leave(hand)?;
    }
    Ok(done)
}

// ... said; a verified one on to the commit.
fn ended_at(hand: &mut Hand, applied: Applied, first: FirstPass) -> Result<Reply, String> {
    let began = karo_os::cpu::began();
    let (tree, base) = (
        hand.tree.display().to_string(),
        Hand::short(&hand.base).to_owned(),
    );
    let again = rerun(hand);
    match applied {
        Applied::Verified { resolved, .. } => {
            hand.ruled(&resolved)?;
            if hand.named.bring {
                return Ok(settled(hand.f, began, onto_staging::left(hand)?));
            }
            committed(hand, first, began)
        }
        Applied::Conflict(stops) => {
            let paths = stops.iter().filter_map(|s| s.split(" (").next());
            // PROCESS: CONFLICT_ASKED_BEFORE_COMPILE.documents_told
            let last = if !hand.named.bring && paths.into_iter().all(confirmed::document) {
                "documents alone conflict, so it asks for no check again: run none, and no ONTO_STAGING=1\n"
            } else {
                ""
            };
            Ok(settled(hand.f, began, said(format!("hand-in: STOPPED - nothing committed: the work is applied onto {tree}'s base {base} uncommitted, with a conflict no rule resolves: {} - resolve by hand each path not marked \"its rule would resolve it\" and `git -C {tree} add -- <path>` it (those marked are resolved by their rule when this runs again); the work is kept at {REFS}{}; then run it again: {again}\n{last}", stops.join(", "), hand.key), 2)))
        }
        Applied::Refused(why) => {
            hand.undo()?;
            Ok(settled(hand.f, began, said(format!("hand-in: refused - nothing applied: {why}; the work is back in the tree uncommitted, on its old base\n"), 2)))
        }
        Applied::NotVerified { fails, resolved } => {
            // kept for the resume, which asks the end again with this list
            hand.ruled(&resolved)?;
            Ok(settled(hand.f, began, said(format!("hand-in: NOT VERIFIED - nothing committed: the work is applied onto {tree}'s base {base} uncommitted, but:\n  {}\nmend it in the tree, then run it again: {again}\n", relocated::told(&fails) + &reverted::told(&hand.tree, &hand.sha, &fails)?), 1)))
        }
    }
}

// The `settle` line of an apply's outcome said without a commit, its code the reply's.
pub(super) fn settled(f: &Found, began: SystemTime, reply: Reply) -> Reply {
    stepped(f, "settle", began, reply.code);
    reply
}
