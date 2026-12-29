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

// rustfmt with `words`, `text` on its standard input, from `dir`: its output, or its words where it failed.
fn rustfmt(world: &World, dir: &Path, words: &[&str], text: &str) -> Result<String, String> {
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
    text: &str,
) -> Result<String, String> {
    let line = known.and_then(|k| Some((k, k.line(world, dir, edition, text)?)));
    if line.as_ref().is_some_and(|(k, line)| k.has(line)) {
        return Ok(text.to_owned());
    }
    let got = rustfmt(world, dir, &["--edition", edition], text);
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
    // whether the coverage report counts it
    counted: bool,
}

impl Source {
    fn of(world: &World, named: &str) -> Result<Self, String> {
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
        })
    }

    // What rustfmt makes of `text` where this file stands ([`answer`]).
    fn answer(&self, world: &World, known: Option<&Known>, text: &str) -> Result<String, String> {
        let dir = self.file.parent().unwrap_or(&world.root);
        answer(world, known, dir, &self.edition, text)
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

// One file formatted, or checked: its line for the reply, and whether it failed. `head` is the file at the tree's HEAD.
fn one(world: &World, named: &str, check: bool, head: &str) -> Result<(String, bool), String> {
    let source = Source::of(world, named)?;
    let (shown, text) = (source.shown.clone(), &source.text);
    let began = karo_event_log::guards::event_log_hooks::began();
    let unrun = |formatted: &str| {
        if check {
            Vec::new()
        } else {
            source.unrun(head, formatted)
        }
    };
    let mut got = source.answer(world, None, text);
    let (mut made, mut moved) = (Vec::new(), String::new());
    if let Ok(formatted) = &got {
        made = unrun(formatted);
        if let Some((mended, count)) = mend::mended(formatted, &made) {
            // formatted again: the mends keep the pieces as they stood, and an assert may fit one line now
            if let Ok(again) = source.answer(world, None, &mended) {
                made = unrun(&again);
                got = Ok(again);
                moved = mend::moved(&shown, count);
            }
        }
    }
    let changes = got.as_ref().is_ok_and(|g| g != text);
    let failed = got.is_err() || (check && changes) || !made.is_empty();
    phase::wrote(
        world,
        "format",
        &[&source.manifest],
        began,
        i32::from(failed),
    );
    Ok(match got {
        Err(words) => (format!("rust-checks: format FAILED on {shown}\n{words}"), true),
        Ok(_) if !changes && made.is_empty() => (format!("rust-checks: format on {shown}: already formatted\n"), false),
        Ok(_) if !changes => (assertline::listing(&[(shown, made)]), true),
        Ok(_) if check => (
            format!("rust-checks: format FAILED on {shown}: rustfmt would change it - run `make format FILE={shown}`\n"),
            true,
        ),
        Ok(formatted) => match written(&source.file, text, &formatted) {
            Ok(()) if made.is_empty() => (format!("{moved}rust-checks: format on {shown}: formatted\n"), false),
            Ok(()) => (moved + &assertline::listing(&[(shown, made)]), true),
            Err(e) => (format!("rust-checks: format FAILED on {shown}: {e}\n"), true),
        },
    })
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

// `karo-gate rust format --file PATH... [--check]`: each file named, alone, and once however often it is named.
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
    let ran = at_once(jobs, |(named, head): (&String, String)| {
        one(world, named, check, &head)
    });
    for ran in ran {
        match ran {
            Err(why) => return usage(&why),
            Ok((line, false)) => stdout.push_str(&line),
            Ok((line, true)) => {
                bad += 1;
                stderr.push_str(&line);
            }
        }
    }
    Reply {
        stdout,
        stderr,
        code: i32::from(bad > 0),
    }
}

// The flag of the question a builder's checks ask of the changed files.
pub(super) const CHANGED: &str = "--changed";

// The Rust files of `crates` the tree changed against its HEAD - edited, added or not yet tracked - that still stand.
fn changed_files(root: &Path, crates: &[String]) -> Vec<String> {
    let crates: Vec<&str> = crates.iter().map(String::as_str).collect();
    let since = karo_base::untracked::since(root, "HEAD");
    let mut args = vec!["diff", "-z", "--name-only"];
    args.extend(since.iter().map(String::as_str));
    args.push("--");
    args.extend(&crates);
    let mut files = super::kept::git_z(root, &args);
    files.extend(karo_base::untracked::under(root, &crates));
    files.retain(|f| crate::checks::has_ext(f, "rs") && root.join(f).is_file());
    files.sort();
    files.dedup();
    files
}

// Each of `files` as the tree's HEAD holds it, or empty where HEAD has no such file (or git cannot say), all from one git: a tree
// that merged can hold thousands of changed files, and a git each would cost seconds.
fn head_texts(root: &Path, files: &[String]) -> Vec<String> {
    let objects: Vec<String> = files.iter().map(|named| format!("HEAD:{named}")).collect();
    cat_blobs(root, &objects)
}

// What a builder's checks say of one changed file.
struct Asked {
    // why it is red, empty where it is not
    red: String,
    // whether the commit's hook will format it
    unformatted: bool,
    // its path, where `make format FILE=` can mend a message named
    mends: Option<String>,
}

fn asked(world: &World, named: &str, head: &str, known: Option<&Known>) -> Result<Asked, String> {
    let source = Source::of(world, named)?;
    let formatted = source
        .answer(world, known, &source.text)
        .map_err(|words| format!("{named}\n{}", words.trim_end()))?;
    let made = source.unrun(head, &formatted);
    let mends = mend::mended(&formatted, &made).map(|_| source.shown.clone());
    Ok(Asked {
        unformatted: formatted != source.text,
        red: if made.is_empty() {
            String::new()
        } else {
            assertline::listing(&[(source.shown, made)])
        },
        mends,
    })
}

// PROCESS: RUST_FORMATTED_ON_COMMIT.once_at_commit
// `karo-gate rust format --changed --check --crate DIR...`: what a builder's checks ask of each Rust file the tree changed under the
// crates named (against HEAD, the untracked ones too), beside the test run's own reading and WRITING NO FILE: the commit's hook formats
// a task's code, once. A file only out of format is no red, and is counted in the one line said.
//
// Red is what no format mends: a file rustfmt cannot read, and an assert's message that will stand on a line of its own once the file is
// formatted and HEAD did not have, since the landing's coverage run would refuse it (`assertline.rs`). Those `make format FILE=` can
// mend are named in one command.
//
// `--check` is asked for by name so that a build made when `--changed` rewrote the files answers with its usage and writes none beside
// the tests.
//
// A text rustfmt has left as it was is not given to it again (`fmtfile/known.rs`), and the line says how many were known. ONE PHASE LINE
// A RUN, from the program's start to its answer.
pub(super) fn check_changed(world: &World, args: &[String]) -> Reply {
    let mut crates: Vec<String> = Vec::new();
    let words = [CHANGED, "--check"];
    let checks = args.iter().any(|a| a == words[1]);
    let mut rest = args.iter().skip(1).filter(|a| !words.contains(&a.as_str()));
    while let Some(word) = rest.next() {
        match (word.as_str(), rest.next()) {
            ("--crate", Some(dirs)) => crates.extend(dirs.split_whitespace().map(str::to_owned)),
            _ => return usage("--changed --check takes --crate <dir> and nothing else"),
        }
    }
    if args.first().map(String::as_str) != Some("format") || crates.is_empty() || !checks {
        return usage("--changed is a format's, with --check, of the crates --crate names");
    }
    let files = changed_files(&world.root, &crates);
    let known = (!files.is_empty()).then(|| Known::of(world)).flatten();
    // against the file as HEAD holds it: a message HEAD already had is no message this tree wrote
    let heads = head_texts(&world.root, &files);
    let jobs = files.iter().zip(heads).collect();
    let ran = at_once(jobs, |(named, head): (&String, String)| {
        asked(world, named, &head, known.as_ref())
    });
    let (mut stderr, mut unformatted, mut mends) = (String::new(), 0, Vec::new());
    for ran in ran {
        match ran {
            Err(why) => {
                stderr.push_str(&["rust-checks: format FAILED on ", &why, "\n"].concat());
            }
            Ok(asked) => {
                stderr.push_str(&asked.red);
                unformatted += usize::from(asked.unformatted);
                mends.extend(asked.mends);
            }
        }
    }
    if !mends.is_empty() {
        let mends = mends.join(" ");
        stderr += &format!(
            "rust-checks: `make format FILE=\"{mends}\"` rewrites each of those messages it can\n"
        );
    }
    let stood = known.map_or(0, Known::close);
    let code = i32::from(!stderr.is_empty());
    let named = serde_json::Map::from_iter([("crates".to_owned(), serde_json::json!(crates))]);
    phase::wrote_with(world, "format", (world.began, code), named);
    Reply {
        stdout: format!(
            "rust-checks: format --changed --check over {}: {} changed Rust file(s), {stood} known as formatted, {unformatted} left for the commit to format\n",
            crates.join(" "),
            files.len()
        ),
        code,
        stderr,
    }
}
