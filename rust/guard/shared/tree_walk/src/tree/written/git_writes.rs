// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused
//
// The git writes of a command as git is given them, for a guard that asks git which files one takes: a write that names a directory, a
// stash or a patch does not say it in its words.

use std::path::{Path, PathBuf};

use super::{branches, dashed, git_args, git_operands, in_order, patched, Way};
use crate::tree::edits::from_command;
use crate::tree::{edits, git_writes_a_file, normpath, steps, walk_judged, Edit, GitRun, Step};

// What the `git apply`s of a command that run at one place take, told from the words and the disk as they stand before it runs.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Applied {
    // The files the patches already on disk name, each from the repository's top.
    pub names: Vec<String>,
    // The command's own diffs, to ask git for their names, where a patch is one the command writes by `git diff|show > p`.
    pub diffs: Vec<DiffRun>,
    // The command adds files to the index, so a diff of it may name one git does not yet track.
    pub adds: bool,
    // The patches a `sed` of the command rewrites, whose names only the text it makes tells.
    pub rewritten: Vec<Rewritten>,
}

// A patch a `sed` of the command rewrites.
#[derive(Debug, PartialEq, Eq)]
pub struct Rewritten {
    pub base: Base,
    // The words of each `sed` over it, in order.
    pub seds: Vec<Vec<String>>,
    // The apply's `-p`.
    pub strip: usize,
}

// The text a `sed` is first given.
#[derive(Debug, PartialEq, Eq)]
pub enum Base {
    Disk(String),
    Text(String),
    Diff(DiffRun),
}

// One write of a file by the command.
struct Made<'a> {
    path: &'a str,
    // Whether a diff's redirect writes it whole, and the text a heredoc puts there.
    diff: bool,
    text: Option<&'a str>,
    sed: bool,
    redirect: bool,
    at: Option<&'a str>,
}

// One `git diff` or `git show` to ask: where it runs, and its words.
#[derive(Debug, PartialEq, Eq)]
pub struct DiffRun {
    pub at: String,
    pub sub: String,
    pub args: Vec<String>,
}

// What the applies of `command` run at `at` take; None where it cannot be told: a patch named by what the walk cannot read, one something
// but a diff or a heredoc writes, a root or a prefix moved, or a diff whose revision an earlier git command of its repository may have
// moved. A loop's patches are each read.
#[must_use]
pub fn applied(command: &str, cwd: &str, home: &str, at: &str) -> Option<Applied> {
    let walk = walk_judged(command, Some(cwd).filter(|c| !c.is_empty()), "", home);
    let diffing = |head: &str| matches!(git_args(head), Some((s, _)) if s == "diff" || s == "show");
    let made: Vec<Made> = walk
        .targets
        .iter()
        .filter(|t| t.how != "read")
        // an appended diff leaves what the file held, which is not read
        .filter_map(|t| {
            let whole = t.redirect && !t.head.contains(">>");
            let text = t.text.as_deref().filter(|_| whole);
            let tool = t.head.split_whitespace().next();
            Some(Made {
                path: t.path.as_deref()?,
                diff: whole && diffing(&t.head),
                text,
                sed: tool.is_some_and(|w| karo_text::spelled::name_of(w) == "sed"),
                redirect: t.redirect,
                at: t.at.as_deref(),
            })
        })
        .collect();
    let (mut out, mut seen) = (Applied::default(), false);
    for run in walk.gits.iter().filter(|g| g.sub == "apply") {
        if run.at.as_deref() != Some(at) {
            continue;
        }
        let (ops, flags) = git_operands(&run.args, &["--directory", "--include", "--exclude"]);
        if flags.contains(&"--directory") {
            return None;
        }
        let strip = flags
            .iter()
            .find_map(|f| f.strip_prefix("-p").and_then(|n| n.parse().ok()))
            .unwrap_or(1);
        for op in ops {
            if op.contains(['$', '`']) {
                return None;
            }
            let p = if op.starts_with('/') {
                normpath(op)
            } else {
                normpath(&format!("{at}/{op}"))
            };
            seen = true;
            let writers: Vec<_> = made.iter().filter(|m| m.path == p).collect();
            if writers.iter().any(|m| m.sed) {
                rewritten((&p, at, strip), command, &made, &walk.gits, &mut out)?;
                continue;
            }
            // git refuses a patch that is not there, and takes nothing
            let unplaced = || walk.targets.iter().any(|t| t.path.is_none());
            if writers.is_empty() && !Path::new(&p).exists() && !unplaced() && stays(&p, command) {
                continue;
            }
            if writers.is_empty() {
                out.names
                    .extend(patched(&std::fs::read_to_string(&p).ok()?, strip));
            }
            for m in writers {
                match m.text {
                    Some(text) => out.names.extend(patched(text, strip)),
                    None if m.diff && strip == 1 => diffs_into(&p, command, &walk.gits, &mut out)?,
                    None => return None,
                }
            }
        }
    }
    seen.then_some(out)
}

// Whether nothing before the last apply of `command` may make the file `p`, which nothing of it names as written: each command is a plain
// reader, or a git command that writes none there.
fn stays(p: &str, command: &str) -> bool {
    let readers = "[ basename cat cd cut date dirname echo export false grep head jq kill ls mkdir printf ps pwd rg rm set sleep sort \
        tail test tr true uniq wc";
    let reading = "add branch diff log ls-files rev-parse show status";
    let writing = "apply checkout commit fetch merge reset restore stash switch";
    let among = |list: &str, w: &str| list.split_whitespace().any(|l| l == w);
    let held = Path::new(p).ancestors().any(|a| a.join(".git").exists());
    let runs: Vec<Vec<String>> = steps(command)
        .iter()
        .filter_map(|s| match s {
            Step::Run { text, .. } => Some(from_command(text).unwrap_or_default()),
            Step::Open | Step::Close => None,
        })
        .collect();
    let git = |words: &[String]| git_args(&words.join(" ")).map(|(sub, _)| sub);
    let last = runs
        .iter()
        .rposition(|w| git(w).as_deref() == Some("apply"));
    runs[..last.unwrap_or(runs.len())].iter().all(|words| {
        // a step of assignments alone runs nothing
        let Some(name) = words.first().map(|w| karo_text::spelled::name_of(w)) else {
            return true;
        };
        if name != "git" {
            return among(readers, name);
        }
        let sub = git(words).unwrap_or_default();
        let free = among(reading, &sub) || (!held && among(writing, &sub));
        free && !git_writes_a_file(&words.join(" "))
    })
}

// The patch `p` of an apply run at `at`, which a `sed` of the command writes, put into `out` with what it is made from; None where that
// cannot be told: a `sed` that cannot be tried, more writers than its base and the `sed`s, or a base that is not one diff, one heredoc or
// a file on disk.
fn rewritten(
    (p, at, strip): (&str, &str, usize),
    command: &str,
    made: &[Made],
    gits: &[GitRun],
    out: &mut Applied,
) -> Option<()> {
    let placed = |f: &str| {
        if f.starts_with('/') {
            normpath(f)
        } else {
            normpath(&format!("{at}/{f}"))
        }
    };
    let is = |f: &Option<String>, path: &str| f.as_deref().is_some_and(|f| placed(f) == path);
    let all = edits(command);
    let over: Vec<&Edit> = all
        .iter()
        .filter(|e| is(&e.out, p) || (e.in_place && e.files.iter().any(|f| is(f, p))))
        .collect();
    let first = made.iter().position(|m| m.path == p && m.sed)?;
    let own = || made.iter().enumerate().filter(|(_, m)| m.path == p);
    let here = own().all(|(_, m)| m.at == Some(at));
    let seds = own().filter(|(_, m)| m.sed).count();
    let in_place = !made[first].redirect;
    let later = over.iter().skip(usize::from(!in_place));
    if !here || seds != over.len() || later.clone().any(|e| !e.in_place || e.out.is_some()) {
        return None;
    }
    // the file the first `sed` reads
    let from = if in_place {
        p.to_owned()
    } else {
        let [Some(f)] = over[0].files.as_slice() else {
            return None;
        };
        placed(f)
    };
    let bases: Vec<(usize, &Made)> = made
        .iter()
        .enumerate()
        .filter(|(_, m)| m.path == from && !(in_place && m.sed))
        .collect();
    // no write of `p` but its base's and the `sed`s'
    let others = own().count() - seds - if in_place { bases.len() } else { 0 };
    let base = match bases[..] {
        _ if others > 0 || (from == p && !in_place) => return None,
        [] => Base::Disk(from),
        [(n, m)] if n < first => match m.text {
            Some(text) => Base::Text(text.to_owned()),
            None if m.diff => {
                let mut one = Applied::default();
                diffs_into(&from, command, gits, &mut one)?;
                let whole = gits.iter().filter(|g| g.out.contains(&from));
                let unread = whole.flat_map(|g| &g.args).any(|a| a.contains(['$', '`']));
                let diff = one.diffs.pop().filter(|_| one.diffs.is_empty());
                Base::Diff(diff.filter(|_| !one.adds && !unread)?)
            }
            None => return None,
        },
        _ => return None,
    };
    let seds: Option<Vec<_>> = over.iter().map(|e| e.args.clone()).collect();
    // an apply may stand before a `sed -i` of its patch, so the text is judged at each step
    out.rewritten.push(Rewritten {
        base,
        seds: seds?,
        strip,
    });
    Some(())
}

// The diffs of `gits` that write the patch `p`, put into `out`; None where one cannot be asked, or where what it says may have been moved
// by a git command before it in its own repository, or where the walk found none.
fn diffs_into(p: &str, command: &str, gits: &[GitRun], out: &mut Applied) -> Option<()> {
    let mut found = None;
    for (n, run) in gits.iter().enumerate() {
        if !run.out.iter().any(|f| f == p) {
            continue;
        }
        found = Some(());
        let diff = asked(run).ok()??;
        let mut before = gits[..n].iter();
        let moved = |g: &GitRun| moves_first(g) && one_repository(g, run);
        let settled = |g: &GitRun| !moved(g) || settles(g);
        if moves_a_ref(command) || !before.clone().all(settled) {
            return None;
        }
        if before.any(moved) {
            out.diffs.extend(since_head(&diff)?);
        }
        out.adds |= gits[..n].iter().any(|g| g.sub == "add");
        if !out.diffs.contains(&diff) {
            out.diffs.push(diff);
        }
    }
    found
}

// Whether a git command that moves a revision brings no other revision's text: a commit, and a reset that names none but HEAD.
fn settles(run: &GitRun) -> bool {
    let (ops, _) = git_operands(&run.args, &[]);
    run.sub == "commit" || (run.sub == "reset" && ops.iter().all(|o| *o == "HEAD"))
}

// The diffs that name now every file `diff` may name once a command that [`settles`] has run: what differs from HEAD and from the index.
// None for one that names another revision, which may be another commit by then.
fn since_head(diff: &DiffRun) -> Option<[DiffRun; 2]> {
    let cut = diff.args.iter().position(|a| a == "--");
    let (head, paths) = diff.args.split_at(cut.unwrap_or(diff.args.len()));
    if diff.sub != "diff" || head.iter().any(|a| !a.starts_with('-') && a != "HEAD") {
        return None;
    }
    let asked = |rev: &[String]| DiffRun {
        at: diff.at.clone(),
        sub: diff.sub.clone(),
        args: [rev, paths].concat(),
    };
    Some([asked(&["HEAD".to_owned()]), asked(&[])])
}

// Whether two git commands may run in one repository, whose work trees share its revisions: a place that tells none may be any.
fn one_repository(a: &GitRun, b: &GitRun) -> bool {
    let (a, b) = (common(a), common(b));
    a.is_none() || b.is_none() || a == b
}

// The git directory the repository of `run` keeps its revisions in, a linked work tree's being the one it was made from.
fn common(run: &GitRun) -> Option<PathBuf> {
    let at = Path::new(run.at.as_deref()?);
    let git = at
        .ancestors()
        .map(|a| a.join(".git"))
        .find(|g| g.exists())?;
    if git.is_dir() {
        return Some(git);
    }
    let link = std::fs::read_to_string(&git).ok()?;
    let own = Path::new(link.strip_prefix("gitdir: ")?.trim());
    Some(own.parent()?.parent()?.to_owned()).filter(|d| d.is_absolute())
}

// Whether a git run may change what a diff of the command says, past the files the diff is asked for now. An apply's own files are
// those of the patches judged here.
fn moves_first(run: &GitRun) -> bool {
    let at = run.at.as_deref().unwrap_or_default();
    let args = dashed(&run.sub, run.args.clone(), at);
    // `checkout <rev> <files>` moves none either
    let (ops, flags) = git_operands(&args, &[]);
    let files = args.iter().any(|a| a == "--") || (ops.len() > 1 && !branches(&flags));
    run.sub != "apply" && unsettles(&run.sub, &args, !files)
}

// The names of a diff that cannot be asked.
struct Unnamed;

// The diff to ask git for `run`'s files: none where it makes no patch, [`Unnamed`] where its names cannot be asked. A pathspec the
// walk cannot read drops them all, which names more files, never fewer.
fn asked(run: &GitRun) -> Result<Option<DiffRun>, Unnamed> {
    if run.sub != "diff" && run.sub != "show" {
        return Ok(None);
    }
    let cut = run.args.iter().position(|a| a == "--");
    let (head, paths) = run.args.split_at(cut.unwrap_or(run.args.len()));
    let has = |names: &[&str]| head.iter().any(|a| names.iter().any(|n| a.starts_with(n)));
    // a `show` of `<rev>:<path>` prints a blob
    let blob = run.sub == "show" && head.iter().any(|a| !a.starts_with('-') && a.contains(':'));
    let listing = has(&[
        "--stat",
        "--numstat",
        "--shortstat",
        "--name-",
        "--quiet",
        "--check",
    ]);
    if blob || (listing && !head.iter().any(|a| a == "-p" || a == "--patch")) {
        return Ok(None);
    }
    let moved = [
        "--output",
        "--relative",
        "--no-prefix",
        "--src-prefix",
        "--dst-prefix",
        "--no-index",
    ];
    let unread = |a: &String| a.contains(['$', '`']);
    if has(&moved) || head.iter().any(unread) {
        return Err(Unnamed);
    }
    let at = run
        .at
        .clone()
        .filter(|d| Path::new(d).is_dir())
        .ok_or(Unnamed)?;
    let shaping = ["-p", "-u", "--patch", "--binary", "--full-index", "--stat"];
    let mut args: Vec<String> = head
        .iter()
        .filter(|a| !shaping.contains(&a.as_str()))
        .cloned()
        .collect();
    if !paths.iter().any(unread) {
        args.extend_from_slice(paths);
    }
    Ok(Some(DiffRun {
        at,
        sub: run.sub.clone(),
        args,
    }))
}

// One git write that brings text other than the committed one.
#[derive(Debug, PartialEq, Eq)]
pub struct GitWrite {
    // Where git runs.
    pub at: String,
    pub sub: String,
    pub args: Vec<String>,
    // The paths it names, a directory or a glob among them as written; where git runs, for a stash or a patch the walk cannot read.
    pub paths: Vec<String>,
    // The verb of each earlier `git stash` of the command that adds to the stashes or takes from them, so moves their numbers.
    pub stashes: Vec<String>,
    // An earlier git command of the command may move a revision or leave a conflict ([`unsettles`]), so what git answers before the
    // command runs is not what stands at this write.
    pub unsettled: bool,
}

// The git writes of `command`, run where `cwd` stands, in its order, a discard left out.
#[must_use]
pub fn git_writes(command: &str, cwd: &str, home: &str) -> Vec<GitWrite> {
    let mut out = Vec::new();
    let (mut stashes, mut unsettled) = (Vec::new(), moves_a_ref(command));
    for (t, files) in in_order(command, cwd, home) {
        let git = git_args(&t.head).filter(|_| !t.redirect);
        let Some((sub, args)) = git else {
            continue;
        };
        let args = dashed(&sub, args, t.path.as_deref().unwrap_or_default());
        let moved = moves_stashes(&sub, &args);
        let unsettles = unsettles(&sub, &args, files.is_empty());
        let paths: Vec<String> = files
            .into_iter()
            .filter_map(|(path, way)| (way == Way::Change).then_some(path))
            .collect();
        // a write the walk cannot place names no path
        if let Some(at) = t.path.filter(|_| !paths.is_empty()) {
            out.push(GitWrite {
                at,
                sub,
                args,
                paths,
                stashes: stashes.clone(),
                unsettled,
            });
        }
        unsettled |= unsettles;
        stashes.extend(moved);
    }
    out
}

// Whether a git command somewhere in `command` moves a revision and writes no tree, so is none of the walk's targets: it is read from the
// command's words, wherever it stands among them.
fn moves_a_ref(command: &str) -> bool {
    command
        .split([';', '&', '|', '\n', '(', ')', '`'])
        .filter_map(git_args)
        .any(|(sub, _)| ["fetch", "remote", "symbolic-ref", "update-ref"].contains(&sub.as_str()))
}

// Whether a git command may move a revision or leave a conflict: a branch switched to does, a `checkout` of named files does not.
fn unsettles(sub: &str, args: &[String], no_files: bool) -> bool {
    match sub {
        "checkout" => no_files,
        "stash" => matches!(args.first().map(String::as_str), Some("pop" | "apply")),
        _ => [
            "am",
            "apply",
            "branch",
            "cherry-pick",
            "commit",
            "merge",
            "pull",
            "rebase",
            "reset",
            "revert",
            "switch",
            "tag",
        ]
        .contains(&sub),
    }
}

// The verb of a `git stash` that moves the stashes' numbers, `stash` alone or with flags alone being `push`; None for any other command.
fn moves_stashes(sub: &str, args: &[String]) -> Option<String> {
    let first = args.first().map_or("push", String::as_str);
    let verb = if first.starts_with('-') || first == "save" {
        "push"
    } else {
        first
    };
    (sub == "stash" && matches!(verb, "push" | "pop" | "drop" | "clear")).then(|| verb.to_owned())
}

#[cfg(test)]
mod tests {
    use super::{applied, git_writes, DiffRun};
    use karo_os::tempdir::TempDir;

    // Each write comes with where it runs and the paths it names, a discard, a read and a redirect left out, and each earlier
    // command that moved the stashes is told.
    // Asserts GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused.
    #[test]
    fn a_git_write_comes_with_its_place_its_words_and_its_paths() {
        let dir = TempDir::new("written-gits");
        std::fs::create_dir(dir.path().join("docs")).unwrap();
        let d = dir.path().to_string_lossy().into_owned();
        let docs = format!("{d}/docs");
        let read = |cmd: &str| -> Vec<(String, String, Vec<String>, String)> {
            git_writes(cmd, &d, "")
                .into_iter()
                .map(|w| (w.at, w.sub, w.paths, w.stashes.join(" ")))
                .collect()
        };
        let row = |at: &str, sub: &str, path: &str, stashes: &str| {
            let paths = vec![path.to_owned()];
            (at.to_owned(), sub.to_owned(), paths, stashes.to_owned())
        };
        assert_eq!(
            read("git checkout old -- docs > log; cd docs && git stash pop"),
            [
                row(&d, "checkout", &docs, ""),
                row(&docs, "stash", &docs, "")
            ]
        );
        for taken in [
            "git stash",
            "git stash -q -- a",
            "git stash push",
            "git stash save x",
        ] {
            let got = read(&format!("{taken}; make; git stash pop -q"));
            assert_eq!(got, [row(&d, "stash", &d, "push")], "{taken}");
        }
        assert_eq!(
            read("git stash list; git stash apply; git stash pop; git stash apply"),
            [
                row(&d, "stash", &d, ""),
                row(&d, "stash", &d, ""),
                row(&d, "stash", &d, "pop")
            ]
        );
        for (before, unsettled) in [
            ("git fetch -q", true),
            ("git -C /else update-ref refs/heads/x y", true),
            ("cd $D; git commit -qm x; cd -", true),
            ("git switch side", true),
            ("git branch -f x y", true),
            ("git merge side", true),
            ("git checkout side", true),
            ("git stash pop", true),
            ("git stash", false),
            ("git checkout old -- docs", false),
            ("git status", false),
        ] {
            let got = git_writes(&format!("{before}; git -C {d} checkout x -- docs"), &d, "");
            let last = got.last().map(|w| w.unsettled);
            assert_eq!(last, Some(unsettled), "{before}");
        }
        for none in ["git checkout -- docs", "git status", "sed -i d a.md"] {
            assert!(read(none).is_empty(), "{none}");
        }
    }

    // What an apply takes: the names of a patch on disk, or the command's own diffs to ask; None where neither tells.
    // Asserts GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused.
    #[test]
    fn an_apply_takes_a_patchs_names_or_the_commands_diffs() {
        let dir = TempDir::new("written-applied");
        let d = dir.path().to_string_lossy().into_owned();
        std::fs::write(dir.path().join("p1"), "--- a/x\n+++ b/x\n").unwrap();
        let read = |cmd: &str| applied(cmd, &d, "", &d);
        assert_eq!(
            read(&format!("git apply {d}/p1")).unwrap().names,
            ["x", "x"]
        );
        let got = read("git add -N .; git diff --binary HEAD -- $(ls) > p; git diff --stat; git -C /nowhere apply p; git apply p").unwrap();
        let asked = DiffRun {
            at: d.clone(),
            sub: "diff".to_owned(),
            args: vec!["HEAD".to_owned()],
        };
        assert_eq!(
            (got.diffs, got.adds, got.names.len()),
            (vec![asked], true, 0)
        );
        let shown = read("git show HEAD:a > q; git show HEAD > p; git apply p").unwrap();
        assert_eq!(
            (shown.diffs.len(), shown.diffs[0].sub.as_str()),
            (1, "show")
        );
        for (heredoc, names) in [
            ("cat > p <<'E'\n--- a/$x\n+++ b/$x\nE\ngit apply p", Some(2)),
            ("cat > p <<E\n--- a/y\n+++ b/y\nE\ngit apply p", Some(2)),
            ("cat > p <<E\n--- a/$x\n+++ b/$x\nE\ngit apply p", None),
            ("cat p1 - > p <<'E'\n--- a/y\nE\ngit apply p", None),
            ("cat >> p <<'E'\n--- a/y\nE\ngit apply p", None),
            (
                "cat > p <<'E'\n--- a/y\nE\nsed -i s/y/z/ p; git apply p",
                Some(0),
            ),
        ] {
            assert_eq!(read(heredoc).map(|a| a.names.len()), names, "{heredoc}");
        }
        assert_eq!(read("F=x; cd . && git apply gone").unwrap().names.len(), 0);
        assert_eq!(
            read("git diff -- $(ls) > q; sed s/x/y/ q > p; git apply p"),
            None
        );
        let after = read("git commit -qm x; git diff --cached > p; git apply p").unwrap();
        let asked: Vec<String> = after.diffs.iter().map(|d| d.args.join(" ")).collect();
        assert_eq!(asked, ["HEAD", "", "--cached"]);
        for none in [
            "git show HEAD:a > p; git apply p",
            "make gone; git apply gone",
            "git apply $(ls)",
            "git apply --directory=a p1",
            "cp p1 p; git apply p",
            "git diff >> p1; git apply p1",
            "git diff > p; git apply -p0 p",
            "git fetch; git diff > p; git apply p",
            "git diff $(cat r) > p; git apply p",
            "git diff --output=p; git diff > p; git apply p",
            "git status",
        ] {
            assert_eq!(read(none), None, "{none}");
        }
    }

    // Catches a patch a `sed` of the command rewrites, or a step before its apply, taken as settled where it cannot be told.
    // Asserts GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused.
    #[test]
    fn a_rewritten_patch_and_the_steps_before_an_apply_are_told_or_refused() {
        let dir = TempDir::new("written-rewritten");
        let d = dir.path().to_string_lossy().into_owned();
        let read = |cmd: &str| applied(cmd, &d, "", &d);
        for free in [
            "(cd .); git apply gone",
            "git status; git apply gone",
            "git commit -qm x; git apply gone",
        ] {
            assert_eq!(read(free).map(|a| a.names.len()), Some(0), "{free}");
        }
        let got = read(&format!("sed s/x/y/ {d}/q > p; git apply p")).unwrap();
        assert_eq!(got.rewritten.len(), 1);
        for none in [
            format!("(cd / && sed -i s/y/z/ {d}/p); git apply p"),
            "sed s/x/y/ a b > p; git apply p".to_owned(),
            "make > p; sed -i s/y/z/ p; git apply p".to_owned(),
            "sed -i s/y/z/ p; make > p; git apply p".to_owned(),
        ] {
            assert_eq!(read(&none), None, "{none}");
        }
    }

    // Catches a diff asked after a git command moved what it says, or one refused where nothing did.
    // Asserts GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused.
    // SLOW: a repository and a linked tree on disk
    #[test]
    fn a_diff_is_asked_only_where_its_repository_has_not_moved_under_it() {
        let dir = TempDir::new("written-moved");
        let d = dir.path().to_string_lossy().into_owned();
        for made in [".git", "w", "other/.git"] {
            std::fs::create_dir_all(dir.path().join(made)).unwrap();
        }
        std::fs::write(
            dir.path().join("w/.git"),
            format!("gitdir: {d}/.git/worktrees/w\n"),
        )
        .unwrap();
        let diffs = |cmd: &str| applied(cmd, &d, "", &d).map(|a| a.diffs.len());
        for (cmd, asked) in [
            ("git reset -q HEAD; git diff > p; git apply p", Some(2)),
            (
                "git -C other commit -qm x; git diff HEAD~1 > p; git apply p",
                Some(1),
            ),
            (
                "git -C w commit -qm x; git diff HEAD~1 > p; git apply p",
                None,
            ),
            ("git diff > p; git log >> p; git apply p", None),
            ("git diff --stat > p; git apply p", None),
            ("git diff --stat -p > p; git apply p", Some(1)),
        ] {
            assert_eq!(diffs(cmd), asked, "{cmd}");
        }
    }
}
