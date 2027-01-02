// `make format FILE=<path>`: rustfmt over the files named and nothing else. `make format` formats every crate, so a builder beside
// another's half-done files would otherwise have to run rustfmt by hand, outside make.
//
// The file goes to rustfmt on its standard input: given a path, rustfmt also formats every file that the named one declares as a `mod`.
// It runs from the file's directory, where it finds a `rustfmt.toml` as `cargo fmt` would, with the edition of the crate that owns the
// file, which `cargo fmt` passes too. The file is written only where rustfmt passed and changed it, so a formatted file keeps its time
// and no kept result moves. Formatting writes no build, so it takes no run lock (`locked_dispatch`), and a one-file format never waits
// for another run's tests.

use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{LazyLock, Mutex, PoisonError};

use fancy_regex::Regex;
use karo_gate_core::record::repo::cat_blobs;

pub(super) mod known;
use known::Known;

use super::assertline::{self, mend};
use super::{cover, phase, re, World};
use crate::Reply;

static EDITION: LazyLock<Regex> = LazyLock::new(|| re(r#"(?m)^\s*edition\s*=\s*"([0-9]+)""#));

const FORM: &str = "make format FILE=<path> (one file, or several: FILE=\"a.rs b.rs\") | make format CRATE=<dir> (one crate)";

fn usage(why: &str) -> Reply {
    Reply {
        stdout: String::new(),
        stderr: format!("karo-gate rust format --file: {why}\nusage: {FORM}\n"),
        code: 2,
    }
}

// The word `make format` and `make static` add: this run was asked for by hand, not by a hand-in or the lane.
pub(super) const BY_HAND: &str = "--by-hand";

// PROCESS: RUST_FORMATTED_ON_COMMIT.once_at_commit
// `make format` and `make static`'s format check in a tree a builder holds do nothing, whatever they name: the hand-in formats that code,
// once. Either answers green, since a builder chains `make format` before a test run, and unformatted code there is no fault yet. In a tree
// no builder holds, the lane's among them, the check is asked as ever. `Ok` is the words to go on with.
pub(super) fn by_hand(tree: &Path, args: &[String]) -> Result<Vec<String>, Reply> {
    let words: Vec<String> = args.iter().filter(|w| *w != BY_HAND).cloned().collect();
    if words.len() < args.len() && super::start::own_start(tree).is_some() {
        return Err(Reply {
            stdout: "rust-checks: nothing formatted - a builder's code is formatted once, by its hand-in (make builder-done)\n".to_owned(),
            stderr: String::new(),
            code: 0,
        });
    }
    Ok(words)
}

// The words of a run naming `--file`: the files and `--check`, or the usage where they are not a format's alone.
fn parse(args: &[String]) -> Result<(Vec<String>, bool), Reply> {
    if args.first().map(String::as_str) != Some("format") {
        return Err(usage(
            "--file names a file to format; no other check takes it",
        ));
    }
    let (mut files, mut check, mut rest) = (Vec::new(), false, args[1..].iter());
    while let Some(word) = rest.next() {
        match word.as_str() {
            "--check" => check = true,
            "--file" => files.push(
                rest.next()
                    .ok_or_else(|| usage("--file wants a path"))?
                    .clone(),
            ),
            "--crate" => return Err(usage("FILE= and CRATE= together - name one")),
            other => return Err(usage(&format!("{other} is not a word of it"))),
        }
    }
    Ok((files, check))
}

// The toolchain's rustfmt, as `cargo_exe` finds cargo: the installed one, else the one on the path.
pub(super) fn rustfmt_exe(toolchain: &Path) -> String {
    let installed = toolchain.join("rustfmt");
    if installed.is_file() {
        installed.display().to_string()
    } else {
        "rustfmt".to_owned()
    }
}

// The crate that owns `file` under the tree's root: the nearest `Cargo.toml` above it that holds a package, and that package's edition
// (2015, rustfmt's and cargo's default, where it names none).
fn owner(root: &Path, file: &Path) -> Result<(PathBuf, String), String> {
    let manifest = file
        .ancestors()
        .skip(1)
        .take_while(|d| d.starts_with(root))
        .map(|d| d.join("Cargo.toml"))
        .find(|m| std::fs::read_to_string(m).is_ok_and(|t| t.contains("[package]")))
        .ok_or("no crate under the tree owns it")?;
    let text = std::fs::read_to_string(&manifest).unwrap_or_default();
    match EDITION
        .captures(&text)
        .ok()
        .flatten()
        .and_then(|c| c.get(1))
    {
        Some(e) => Ok((manifest, e.as_str().to_owned())),
        None if !text.contains("edition") => Ok((manifest, "2015".to_owned())),
        None => Err(format!(
            "its edition is not a literal in {} - name it there as edition = \"2021\"",
            manifest.display()
        )),
    }
}

// rustfmt with `words`, `text` on its standard input, from `dir`: its output, or its words where it failed. `asked` is whether it only says if the
// text is formatted, none where it is given no text: a start over one is noted here, whoever asks it (`formats.rs`).
fn rustfmt(
    world: &World,
    dir: &Path,
    words: &[&str],
    (text, asked): (&str, Option<bool>),
) -> Result<String, String> {
    if let Some(asked) = asked {
        world.formats.starts(asked);
    }
    let exe = rustfmt_exe(&world.path_dir);
    // a test's fake rustfmt answers here, nothing started; no other build asks
    #[cfg(test)]
    if let Some(ran) = super::tests::fakes::answer(
        Some(dir),
        &exe,
        &words.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>(),
        &std::collections::BTreeMap::new(),
        text,
    ) {
        return if ran.code == 0 {
            Ok(ran.stdout)
        } else {
            Err(ran.stderr)
        };
    }
    let spawned = Command::new(exe)
        .args(words)
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match spawned {
        Ok(child) => child,
        Err(e) => return Err(format!("cannot start rustfmt: {e}\n")),
    };
    // rustfmt reads the whole input before it writes, so the input is written whole before the output is read
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(text.as_bytes());
    }
    // a wait that fails is a failed run with no words of its own
    let out = child.wait_with_output().ok();
    let passed = out.as_ref().is_some_and(|o| o.status.success());
    let (stdout, stderr) = out.map(|o| (o.stdout, o.stderr)).unwrap_or_default();
    if passed {
        Ok(String::from_utf8_lossy(&stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&stderr).into_owned())
    }
}

// What rustfmt makes of `text`; a `known` text is given back as it is, and no rustfmt started. One that rustfmt now leaves as it was is
// kept.
fn answer(
    world: &World,
    known: Option<&Known>,
    dir: &Path,
    edition: &str,
    (text, check): (&str, bool),
) -> Result<String, String> {
    let line = known.and_then(|k| Some((k, k.line(world, dir, edition, text)?)));
    if line.as_ref().is_some_and(|(k, line)| k.has(line)) {
        return Ok(text.to_owned());
    }
    let got = rustfmt(world, dir, &["--edition", edition], (text, Some(check)));
    if let (Some((k, line)), true) = (line, got.as_ref().is_ok_and(|g| g == text)) {
        k.keep(line);
    }
    got
}

// `formatted` written to `file` in place of `text`. The rustfmt between its reading and this may take part of a second, so an edit made
// meanwhile is looked for and kept: the file is then refused, not written over.
pub(super) fn written(file: &Path, text: &str, formatted: &str) -> std::io::Result<()> {
    if std::fs::read_to_string(file)? != text {
        return Err(std::io::Error::other(
            "it was edited while it was formatted, and is left as edited - run this again",
        ));
    }
    std::fs::write(file, formatted)
}

// One Rust file as it is given to rustfmt.
struct Source {
    file: PathBuf,
    // its path from the tree's root
    shown: String,
    manifest: PathBuf,
    edition: String,
    text: String,
    // whether it is only asked if it is formatted
    check: bool,
    // whether the coverage report counts it
    counted: bool,
}

impl Source {
    fn of(world: &World, named: &str, check: bool) -> Result<Self, String> {
        let file = world.root.join(named);
        if !file.is_file() {
            return Err(format!("{named}: no such file"));
        }
        if file.extension().and_then(|e| e.to_str()) != Some("rs") {
            return Err(format!("{named}: not a Rust file"));
        }
        let (manifest, edition) =
            owner(&world.root, &file).map_err(|why| format!("{named}: {why}"))?;
        let text = std::fs::read_to_string(&file).map_err(|e| format!("{named}: {e}"))?;
        Ok(Self {
            shown: shown(world, named),
            counted: assertline::counted(manifest.parent().unwrap_or(&world.root), &file),
            file,
            manifest,
            edition,
            text,
            check,
        })
    }

    // What rustfmt makes of `text` where this file stands ([`answer`]).
    fn answer(&self, world: &World, known: Option<&Known>, text: &str) -> Result<String, String> {
        let dir = self.file.parent().unwrap_or(&world.root);
        answer(world, known, dir, &self.edition, (text, self.check))
    }

    // PROCESS: COVERAGE_FLOOR_FULL.unrun_message_named
    // The asserts' messages on a line of their own in `formatted` that the file at the tree's HEAD did not have, whether rustfmt puts
    // them there or the tree's change wrote them so.
    fn unrun(&self, head: &str, formatted: &str) -> Vec<assertline::Hit> {
        if self.counted {
            assertline::created(head, formatted)
        } else {
            Vec::new()
        }
    }
}

// `named` as a path from the tree's root.
fn shown(world: &World, named: &str) -> String {
    let file = world.root.join(named);
    let shown = file.strip_prefix(&world.root).unwrap_or(&file);
    shown.display().to_string()
}

// What came of one file: its line for the reply, whether it failed, and its crate's manifest.
type Done = (String, bool, PathBuf);

// One file formatted, or checked. `head` is the file at the tree's HEAD.
fn one(
    world: &World,
    named: &str,
    check: bool,
    head: &str,
    known: Option<&Known>,
) -> Result<Done, String> {
    let source = Source::of(world, named, check)?;
    let (shown, text) = (source.shown.clone(), &source.text);
    let unrun = |formatted: &str| {
        if check {
            Vec::new()
        } else {
            source.unrun(head, formatted)
        }
    };
    let mut got = source.answer(world, known, text);
    let (mut made, mut moved) = (Vec::new(), String::new());
    if let Ok(formatted) = &got {
        made = unrun(formatted);
        if let Some((mended, count)) = mend::mended(formatted, &made) {
            // formatted again: the mends keep the pieces as they stood, and an assert may fit one line now
            if let Ok(again) = source.answer(world, known, &mended) {
                made = unrun(&again);
                got = Ok(again);
                moved = mend::moved(&shown, count);
            }
        }
    }
    let changes = got.as_ref().is_ok_and(|g| g != text);
    let (line, failed) = match got {
        Err(words) => (format!("rust-checks: format FAILED on {shown}\n{words}"), true),
        Ok(_) if !changes && made.is_empty() => (format!("rust-checks: format on {shown}: already formatted\n"), false),
        Ok(_) if !changes => (assertline::listing(&[(shown, made)]), true),
        Ok(_) if check => (
            format!("rust-checks: format FAILED on {shown}: rustfmt would change it - run `make format FILE={shown}`\n"),
            true,
        ),
        Ok(formatted) => match written(&source.file, text, &formatted) {
            Ok(()) => {
                // asked of its own output too, which is kept where it stands, so that a hand-in run again starts no rustfmt for it
                if known.is_some() {
                    let _ = source.answer(world, known, &formatted);
                }
                if made.is_empty() {
                    (format!("{moved}rust-checks: format on {shown}: formatted\n"), false)
                } else {
                    (moved + &assertline::listing(&[(shown, made)]), true)
                }
            }
            Err(e) => (format!("rust-checks: format FAILED on {shown}: {e}\n"), true),
        },
    };
    Ok((line, failed, source.manifest))
}

// How many files are formatted at once. A file waits almost wholly on its own rustfmt, half of whose time is its start, so one after
// another they took 26 s for 500. A knob, the commit hook's own number (`scripts/git-hooks/pre-commit`).
// PROCESS: GUESS
const AT_ONCE: usize = 8;

// `format` of each of `jobs`, [`AT_ONCE`] side by side, their answers in the jobs' order. A job reads, formats and writes its file
// itself: were the writes kept to the end, an edit made meanwhile would be lost. So no two jobs may name one file.
fn at_once<T: Send, R: Send>(jobs: Vec<T>, format: impl Fn(T) -> R + Sync) -> Vec<R> {
    let width = jobs.len().min(AT_ONCE);
    let queue = Mutex::new(jobs.into_iter().enumerate());
    let done = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..width {
            s.spawn(|| {
                while let Some((at, job)) = cover::next(&queue) {
                    let ran = format(job);
                    done.lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push((at, ran));
                }
            });
        }
    });
    let mut done = done.into_inner().unwrap_or_else(PoisonError::into_inner);
    done.sort_by_key(|(at, _)| *at);
    done.into_iter().map(|(_, ran)| ran).collect()
}

// PROCESS: RUST_FORMATTED_ON_COMMIT.once_at_commit
// `karo-gate rust format --file PATH... [--check]`: each file named, alone, and once however often it is named. A hand-in asks it of the
// files it is about to commit, a task's one format. A text rustfmt has left as it was is not given to it again (`fmtfile/known.rs`).
// ONE PHASE LINE A RUN THAT STARTED A RUSTFMT, from the program's start to its answer: one that knew every text formatted nothing.
pub(super) fn format_files(world: &World, args: &[String]) -> Reply {
    let (files, check) = match parse(args) {
        Ok(parsed) => parsed,
        Err(reply) => return reply,
    };
    let (mut stdout, mut stderr, mut bad) = (String::new(), String::new(), 0);
    let mut met = BTreeSet::new();
    let files: Vec<&String> = files
        .iter()
        .filter(|named| {
            let at = world.root.join(named);
            met.insert(std::fs::canonicalize(&at).unwrap_or(at))
        })
        .collect();
    let rel: Vec<String> = files.iter().map(|named| shown(world, named)).collect();
    let jobs = files
        .into_iter()
        .zip(head_texts(&world.root, &rel))
        .collect();
    let known = Known::of(world);
    let ran = at_once(jobs, |(named, head): (&String, String)| {
        one(world, named, check, &head, known.as_ref())
    });
    let started = world.formats.first().is_some();
    known.into_iter().for_each(Known::close);
    let mut manifests = BTreeSet::new();
    for ran in ran {
        let (line, failed, manifest) = match ran {
            Ok(done) => done,
            Err(why) => return usage(&why),
        };
        manifests.insert(manifest);
        if failed {
            bad += 1;
            stderr.push_str(&line);
        } else {
            stdout.push_str(&line);
        }
    }
    let (code, manifests) = (i32::from(bad > 0), Vec::from_iter(manifests));
    if started {
        phase::wrote_format(world, "format", &manifests, (world.began, code));
    }
    Reply {
        stdout,
        stderr,
        code,
    }
}

// Each of `files` as the tree's HEAD holds it, or empty where HEAD has no such file (or git cannot say), all from one git: a tree
// that merged can hold thousands of changed files, and a git each would cost seconds.
fn head_texts(root: &Path, files: &[String]) -> Vec<String> {
    let objects: Vec<String> = files.iter().map(|named| format!("HEAD:{named}")).collect();
    cat_blobs(root, &objects)
}
