// Where a command's writes land: the effective directory walked through the command's own `cd`s, variables and subshells, every write
// classified by where it lands - the mirror, a clone or elsewhere - and a write that lands in the mirror by where the shell stands
// rewritten into the session's clone, the rewrite judged again so that it never returns a command it would refuse.

use fancy_regex::Regex;

use karo_text::shape::strip_heredocs;

mod bind;
mod carried;
mod cdpath;
mod class;
mod edits;
mod env;
mod file_tools;
mod git;
mod git_run;
mod known;
mod last_word;
mod make_dir;
mod marks;
mod moves;
mod names;
mod options;
mod posix;
pub mod program;
mod py_c;
mod python;
mod quoted;
mod reach;
mod redirect;
mod settled;
mod split;
mod step;
mod steps;
mod unsure;
mod verdict;
pub mod written;

pub use carried::fed_by;
#[cfg(test)]
use class::class_under;
pub use class::classify;
use class::TREE_DIRS;
pub use edits::{edits, Edit};
use env::{
    assignments, env_from, expand, is_word, joined, look_refuses, mktemp_words, resolve,
    substituted, words, Env, FUNCTION_DEF,
};
pub use file_tools::NOT_TEXT;
use file_tools::{
    path_write, tool_paths, writes_files, writes_in, Write, CHMOD_MODE, FILE_TOOLS_LAST,
};
pub use git::{git_valued, git_writes_a_file};
pub use git_run::GitRun;
use git_run::Runs;
use known::{begins, cd_class, known_place, settled, Known};
pub use marks::glob_is;
pub use names::name_places;
pub use posix::normpath;
use posix::{join, relpath};
pub use py_c::files::changes_files;
use python::{
    carry_heredocs, program_of, python_c, stdin_dash, with_argv, Judge, Program, Stdin,
    HEREDOC_WORD, PYTHON,
};
use quoted::{blanked, quotes_to_paths, strip_quote_chars};
use redirect::{no_file_out, redirects};
pub use settled::settled_words;
use split::{segments, Piece};
use step::{cd_step, run_program};
pub use steps::{printed, steps, uncommented, Step};
pub use verdict::{context_line, explain, judge, Verdict};
#[cfg(test)]
use {
    env::{mktemp_call, ASSIGN, CONTINUED, MKTEMP},
    python::PYTHON_C_BEFORE,
    quoted::{held, nested_spans, plain_quote_body, unheld},
};

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("a guard's own pattern: {e}"))
}

// A command whose heredoc bodies are carried out (`carry_heredocs`) as the walk splits it.
fn sanitize(carried: &str, programs: Vec<Program>) -> (String, Vec<Program>) {
    let (text, programs) = quotes_to_paths(carried, programs);
    // after the heredoc bodies and the quoted strings are out of the text, so a `\` at the end of a body's line is the body's
    let text = joined(&text);
    (no_file_out(&text), programs)
}

// One write found by the walk: where it lands, its class, how it was reached, the segment it is in, and the Python program it
// comes from (a `-c` program, one run from stdin or, in `walk_scripts`, a script file's text, in which make-only reads the files a
// writer names), None for any other write. `head` is the segment from its command on (`command_head`): `segment` is cut at 120
// characters, and a command behind long `VAR=value` prefixes is lost from it.
#[derive(Debug, Clone)]
pub struct Target {
    pub path: Option<String>,
    pub class: &'static str,
    pub how: &'static str,
    pub segment: String,
    // The segment uncut: make-only pairs a statement's words with it, and the cut loses a long statement's last word, its path.
    // `segment` keeps the cut, which a reader of its end must allow for.
    pub whole: String,
    pub program: Option<String>,
    pub head: String,
    // Whether a redirect (`> f`, `>> f`) is the write, not its program: the context cap's wrap-up band judges where a redirect
    // lands, while `make`'s own write where it stands is the stop point's.
    pub redirect: bool,
    // Where the shell stood as the segment ran, if known: the paths of a redirected `git diff` are read from there. A `cd`'s own
    // redirects carry none.
    pub at: Option<String>,
    // Where else the write lands, had a `cd` before it failed and the shell stood elsewhere (`unsure`).
    pub elsewhere: Vec<String>,
    // Where a write the walk cannot place begins (`begins`); `path` is None beside it.
    pub begun: Option<String>,
    // Whether it is where an `mv` puts what it moves, not a file it takes away (`moves`).
    pub into: bool,
    // The text a `cat > f <<EOF` puts there, None where the shell would expand some of it or `cat` reads another file too.
    pub text: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Walk {
    pub targets: Vec<Target>,
    pub final_dir: Option<String>,
    pub cd_into_main: bool,
    pub standing: &'static str,
    // Every git command, a reading one too, with the repository it lands in, in the command's order.
    pub gits: Vec<GitRun>,
}

// The effective directory through the command, and every write with where it lands, as the guards that read a walk's paths see it
// (house style and the builder pool among them). A Python program run from stdin is no target here: house style holds that what a
// program in a heredoc writes cannot be known, and leaves such a command alone.
#[must_use]
pub fn walk(cmd: &str, start: Option<&str>, main: &str, home: &str) -> Walk {
    walk_in(cmd, start, main, home, Judge::Plain)
}

// The walk as the guards that judge a write in a tree read it (main-tree, gm-tree and the coordinator's among them): a Python program
// run from stdin whose body can write is a write where the shell stands.
#[must_use]
pub fn walk_judged(cmd: &str, start: Option<&str>, main: &str, home: &str) -> Walk {
    walk_in(cmd, start, main, home, Judge::Stdin)
}

// The judged walk with a program run from a script file (`python3 <path>.py`) read as one run from stdin is. Its text is what the
// command's own `cat > <path> <<EOF` wrote before the run, else the file as it stands at the call. Make-only and gate-write's
// shell-write check read it.
#[must_use]
pub fn walk_scripts(cmd: &str, start: Option<&str>, main: &str, home: &str) -> Walk {
    walk_in(cmd, start, main, home, Judge::Scripts)
}

// The walk of each binding of the command's variables (`bind::bound_texts`), their writes together: a command is judged by every
// value its names take, so a write that lands in several places counts in each.
fn walk_in(cmd: &str, start: Option<&str>, main: &str, home: &str, judge: Judge) -> Walk {
    let mut programs = Vec::new();
    // a comment's words are no arguments: read as such, the last word of `cp a b # a note` is where the copy lands
    let carried = uncommented(&carry_heredocs(cmd, &mut programs));
    let mut texts = bind::bound_texts(&carried).into_iter().peekable();
    // a target shows its segment as the command holds it, which guards find in the command (`make_only_hooks`), not as bound
    let shown = if texts.peek().is_some_and(|t| *t != carried) {
        let (text, _) = sanitize(&carried, programs.clone());
        seg_texts(&segments(&text, &mut Vec::new()))
    } else {
        Vec::new()
    };
    let first = texts.next().unwrap_or_default();
    let walk_of = |text: &str| walk_text(text, programs.clone(), &shown, start, main, home, judge);
    let mut walk = walk_of(&first);
    for text in texts {
        let more = walk_of(&text);
        for t in more.targets {
            if !walk.targets.iter().any(|w| {
                (&w.path, &w.begun, w.class, w.how, w.into)
                    == (&t.path, &t.begun, t.class, t.how, t.into)
            }) {
                walk.targets.push(t);
            }
        }
        for g in more.gits {
            if !walk.gits.contains(&g) {
                walk.gits.push(g);
            }
        }
        walk.cd_into_main |= more.cd_into_main;
        if walk.final_dir != more.final_dir {
            walk.final_dir = None;
        }
    }
    // a guard that names its main checkout judges that by each of its names itself, and has the places as the command reaches them
    if main.is_empty() {
        walk = names::walk_by_git(walk);
    }
    walk
}

// Where a `cd` moved the shell, for `$PWD` and `$OLDPWD` (`cd /tmp && echo x > $OLDPWD/f` writes where the shell stood); a place the
// walk cannot resolve is unknown.
fn moved(env: &mut Env, pwd: Option<String>, oldpwd: Option<String>) {
    for (name, place) in [("PWD", pwd), ("OLDPWD", oldpwd)] {
        env.insert(
            name.to_owned(),
            place.unwrap_or_else(|| bind::UNREAD.to_owned()),
        );
    }
}

// Every simple command `cmd` runs, as the walk splits it: heredoc bodies carried out and quoted strings stood in for, so neither a
// body's lines nor a quoted `make decide` is a command; the commands of a subshell and of a `$(...)` are among them. Each is its
// segment's text, its words as the walk reads them.
#[must_use]
pub fn commands(cmd: &str) -> Vec<String> {
    let mut programs = Vec::new();
    let carried = carry_heredocs(cmd, &mut programs);
    let (text, _) = sanitize(&carried, programs);
    seg_texts(&segments(&text, &mut Vec::new()))
}

// Each of [`commands`] with the command whose output a pipe feeds it straight in, where one does: `printf x | git ...` pairs the git
// with the `printf`; a command after `;` or `&&`, or fed by a subshell's output (`(...) | git ...`), has none.
#[must_use]
pub fn fed(cmd: &str) -> Vec<(String, Option<String>)> {
    let mut programs = Vec::new();
    let carried = carry_heredocs(cmd, &mut programs);
    let (text, _) = sanitize(&carried, programs);
    let pieces = segments(&text, &mut Vec::new());
    let mut out: Vec<(String, Option<String>)> = Vec::new();
    let mut prev: Option<&str> = None;
    for p in &pieces {
        match p {
            Piece::Seg(s, piped) => {
                out.push((s.clone(), prev.filter(|_| *piped).map(str::to_owned)));
                prev = Some(s);
            }
            Piece::Group(_) => {}
            _ => prev = None,
        }
    }
    out
}

// One of [`commands`] as its command wrote it, for a message: the quoted text its stand-ins hold shown again.
#[must_use]
pub fn shown(command: &str) -> String {
    quoted::shown(command)
}

fn seg_texts(pieces: &[Piece]) -> Vec<String> {
    pieces
        .iter()
        .filter_map(|p| match p {
            Piece::Seg(s, _) => Some(s.clone()),
            _ => None,
        })
        .collect()
}

// Where a `cd` or `pushd` moves the shell, `$PWD` and `$OLDPWD` with it, and the class the hint takes where the walk knows it.
fn cd_to(
    toks: &[&str],
    env: &mut Env,
    (home, main): (&str, &str),
    eff: Option<String>,
    back: Option<String>,
) -> (Option<String>, Option<&'static str>) {
    let word = cdpath::word(toks);
    let back = back.filter(|_| word == cdpath::Arg::Word("-"));
    let arg = match word {
        // a `pushd -n`, or one bash refuses, leaves the shell, `$PWD` and `$OLDPWD` where they were
        cdpath::Arg::Stays => return (eff, None),
        cdpath::Arg::Word(t) => Some(t),
        cdpath::Arg::Home => None,
        // a place of the directory stack, which the walk does not keep: unplaced, read as a `cd -` to nowhere known is
        cdpath::Arg::Stack => Some("-"),
    };
    // a `CDPATH` the command sets or exports, else the environment's (`env_from`), takes the word as bash takes it
    let via = arg.filter(|t| *t != "-").map(|t| {
        let word = substituted(strip_quote_chars(t), env, home);
        cdpath::through(&word, env.get("CDPATH").map(String::as_str), eff.as_deref())
    });
    let known = match (&via, arg) {
        (Some(cdpath::Via::Unread), Some(t)) => Some(known_place(t, env, home, eff.as_deref())),
        _ => None,
    };
    let to = match (via, arg) {
        (_, None) => Some(home.to_owned()),
        (Some(cdpath::Via::To(to)), _) => Some(to),
        (Some(cdpath::Via::Unread), Some(t)) => resolve(t, env, home, eff.as_deref()),
        _ => back,
    };
    moved(env, to.clone(), eff);
    let class = cd_class(to.as_deref(), known, main);
    (to, class)
}

// What a subshell's opening saves and its close puts back: where the shell stands and how well that is known, what fed a
// substitution's segment, `PWD` and `OLDPWD`, and the doubt of a `cd` failed.
type Outer = (
    Option<String>,
    &'static str,
    Option<Option<String>>,
    (Option<String>, Option<String>),
    unsure::Unsure,
);

// A subshell opened or closed by `piece`: `stack` holds what stands outside each one open.
fn bracket(
    piece: &Piece,
    stack: &mut Vec<Outer>,
    (eff, hint): (&mut Option<String>, &mut &'static str),
    (unsure, last): (&mut unsure::Unsure, &mut last_word::Last),
    env: &mut Env,
    prev: &mut Option<String>,
) {
    if matches!(piece, Piece::Push | Piece::SubPush) {
        let feeds = matches!(piece, Piece::SubPush).then(|| prev.clone());
        let dirs = (env.get("PWD").cloned(), env.get("OLDPWD").cloned());
        stack.push((eff.clone(), *hint, feeds, dirs, unsure.enter()));
        *last = last_word::Last::default();
    } else if let Some((e, h, feeds, (pwd, oldpwd), u)) = stack.pop() {
        (*eff, *hint) = (e, h);
        unsure.leave(u);
        *last = last_word::Last::default();
        moved(env, pwd, oldpwd);
        match feeds {
            Some(p) => *prev = p,
            None => unsure.subshell(),
        }
    }
}

// The writes of one segment `run`, the shell standing at `at`: what it writes, how many of them are its own words', the Python
// program it runs, and whether it runs one from stdin that the walk cannot read.
fn segment_writes(
    run: (&str, &[&str], Option<&str>),
    programs: &[Program],
    env: &Env,
    written: &mut Vec<(String, Program)>,
    (home, at): (&str, Option<&str>),
    judge: Judge,
) -> (Vec<Write>, usize, Option<String>, bool) {
    let (seg, toks, _) = run;
    let mut unread = false;
    let mut writes = writes_in(seg, programs, env, home, at);
    let own = writes.len();
    // the `-c` program's write is the segment's first, as `writes_in` finds it
    let mut program = c_program(toks, programs);
    // a Python program run from stdin is judged by the same reader as a `-c` program: a writer is a write where the shell
    // stands, and a read is no target. One the walk cannot read makes every `-c` read of the command a write where it stands,
    // since the program may be what writes
    let (stdin, script) = run_program(run, programs, written, env, (home, at), judge);
    match stdin {
        Stdin::Unread => unread = true,
        Stdin::Program(q, body) if judge != Judge::Plain && !py_c::reads(&body, q, at) => {
            // one run from stdin writing only through `sys.argv` reads where it stands and writes each word past its `-` that it
            // names, as a `-c` program does; so does a script file's, each word past its path
            let after = |d: usize| toks.get(d + 1..).unwrap_or_default();
            let placed = stdin_dash(toks)
                .or(script)
                .and_then(|d| py_c::stdin_argv_places(q, &body, after(d), env, home, at));
            let how = if placed.is_some() { "read" } else { "shell" };
            let first = std::iter::once((at.map(str::to_owned), how, Known::Shell));
            writes.splice(0..0, first.chain(placed.into_iter().flatten()));
            program = Some(body);
        }
        Stdin::None | Stdin::Program(..) => {}
    }
    (writes, own, program, unread)
}

// One segment's writes put among `targets`, the first `own` of them also at each place the shell may stand beside `eff`.
fn placed(
    targets: &mut Vec<Target>,
    (writes, own, program): (Vec<Write>, usize, Option<String>),
    (seg, toks): (&str, &[&str]),
    (programs, env, home): (&[Program], &Env, &str),
    (eff, hint, main): (Option<&str>, &'static str, &str),
    (showing, elsewhere): (&str, &[String]),
) {
    let first_redirect = writes.len() - redirects(seg).len(); // `writes_in` puts them last
    let program = program.map(|b| with_argv(&b, toks, env, home, eff)); // a root it takes from argv
    let placing = (first_redirect, program, eff, moves::into(toks));
    let first = targets.len() + first_redirect;
    place(targets, writes, placing, showing, hint, main);
    if let Some(text) = python::heredoc_copied(seg, toks, programs) {
        targets[first..]
            .iter_mut()
            .for_each(|t| t.text = Some(text.clone()));
    }
    unsure::mark(targets, own, elsewhere, |at| {
        let found = writes_in(seg, programs, env, home, Some(at));
        let lands = |(p, _, known): Write| begins(p.as_deref(), &known).or(p);
        found.into_iter().map(lands).collect()
    });
}

// A segment's `cd`, `pushd` or `popd` taken, with what it may leave in doubt; true where the segment is such a move.
fn took_a_move(
    (seg, toks): (&str, &[&str]),
    (unsure, piped): (&mut unsure::Unsure, bool),
    env: &mut Env,
    (home, main): (&str, &str),
    (eff, hint, cd_into_main): (&mut Option<String>, &mut &'static str, &mut bool),
    (targets, showing): (&mut Vec<Target>, &str),
) -> bool {
    let back = unsure.back(eff.as_deref());
    unsure.leaving(toks, eff.as_deref());
    let at = (&mut *eff, hint, cd_into_main);
    let moves = cd_step((seg, toks), env, (home, main, back), at, targets, showing);
    unsure.ran((seg, toks), eff.as_deref(), piped);
    moves
}

fn walk_text(
    carried: &str,
    programs: Vec<Program>,
    shown: &[String],
    start: Option<&str>,
    main: &str,
    home: &str,
    judge: Judge,
) -> Walk {
    let mut env = env_from(carried, start, home);
    let (text, programs) = sanitize(carried, programs);
    let mut subs = Vec::new();
    let pieces = segments(&text, &mut subs);
    let bound_segs = seg_texts(&pieces);
    let mut shown = Some(shown)
        .filter(|s| s.len() == bound_segs.len())
        .unwrap_or(&bound_segs)
        .iter();
    mktemp_words(&mut env, &subs, home);
    let mut eff: Option<String> = start.map(str::to_owned);
    let mut hint = classify(eff.as_deref(), main); // where the shell was last known to be
    let (mut stack, mut targets, mut cd_into_main) = (Vec::new(), Vec::new(), false);
    let (mut prev, mut unread, mut gits) = (None::<String>, false, Runs::of(carried, &programs));
    let mut written: Vec<(String, Program)> = Vec::new(); // the scripts the command's own heredocs write
    let mut unsure = unsure::Unsure::at(start); // where else the shell may stand, a `cd` failed
    let mut last = last_word::Last::default(); // the last command's last word, `$_`
    for piece in pieces {
        let (seg, piped) = match piece {
            // a substitution's segments are no upstream of its word's command: the segment before it is
            Piece::Push | Piece::SubPush | Piece::Pop | Piece::SubPop => {
                let at = (&mut eff, &mut hint);
                let said = (&mut unsure, &mut last);
                bracket(&piece, &mut stack, at, said, &mut env, &mut prev);
                continue;
            }
            // a brace group runs in the shell itself, so its opening and close save and restore nothing: a `cd` in it holds after it
            Piece::Sep(_) | Piece::Group(_) => {
                unsure.parted(&piece);
                continue;
            }
            Piece::Seg(s, piped) => (s, piped),
        };
        let upstream = prev.replace(seg.clone()).filter(|_| piped);
        let showing = shown.next().unwrap_or(&seg).clone();
        let toks = words(&seg);
        let elsewhere = unsure.places(eff.as_deref());
        last.read(&mut env, unsure.sep_before());
        bind::read_where_it_stands(&seg, &mut env, home);
        last.ran(&toks, &env, home, (unsure.sep_before(), piped));
        let at = (&mut eff, &mut hint, &mut cd_into_main);
        let into = (&mut targets, showing.as_str());
        let doubt = (&mut unsure, piped);
        if took_a_move((&seg, &toks), doubt, &mut env, (home, main), at, into) {
            continue;
        }
        let at = eff.as_deref();
        let run = (seg.as_str(), &toks[..], upstream.as_deref());
        gits.ran(run, &programs, &env, (home, at));
        let (writes, own, program, unreadable) =
            segment_writes(run, &programs, &env, &mut written, (home, at), judge);
        unread |= unreadable;
        placed(
            &mut targets,
            (writes, own, program),
            (&seg, &toks),
            (&programs, &env, home),
            (eff.as_deref(), hint, main),
            (&showing, &elsewhere),
        );
    }
    for t in targets.iter_mut().filter(|t| unread && t.how == "read") {
        t.how = "shell";
    }
    Walk {
        targets,
        final_dir: eff,
        cd_into_main,
        standing: classify(start, main),
        gits: gits.found,
    }
}

// The body of the `-c` program a Python segment runs, if it runs one.
fn c_program(toks: &[&str], programs: &[Program]) -> Option<String> {
    python_c(toks)
        .filter(|_| {
            toks.first()
                .is_some_and(|h| PYTHON.is_match(h.rsplit('/').next().unwrap_or(h)))
        })
        .and_then(|at| program_of(toks.get(at + 1), programs))
        .map(|(_, body)| body.clone())
}

// What `place` is told of a segment beside its writes: its first redirect, its program, where the shell stood, an `mv`'s destination.
type Placing<'a> = (usize, Option<String>, Option<&'a str>, Option<usize>);

// One segment's writes as the walk's targets, each classed from the hint where the shell was last known. The writes from
// `first_redirect` on are its redirects, and the first is its `-c` program's; a `cd`'s redirects are placed here too.
fn place(
    targets: &mut Vec<Target>,
    writes: Vec<Write>,
    (first_redirect, mut program, at, into): Placing,
    showing: &str,
    hint: &'static str,
    main: &str,
) {
    let blank = blanked(showing);
    let shown = HEREDOC_WORD.replace_all(bind::from_command(&blank), "<<BODY");
    for (k, (path, how, known)) in writes.into_iter().enumerate() {
        let class = settled(path.as_deref(), &known, hint, main);
        let begun = begins(path.as_deref(), &known);
        targets.push(Target {
            class,
            path,
            begun,
            how,
            segment: shown.chars().take(120).collect(),
            whole: shown.to_string(),
            program: if k == 0 { program.take() } else { None },
            head: command_head(&shown),
            redirect: k >= first_redirect,
            at: at.map(str::to_owned),
            elsewhere: Vec::new(),
            into: into == Some(k),
            text: None,
        });
    }
}

mod head;
pub use head::{command_head, owner, realpath, HEAD_WRAPPERS};
pub use options::operands;
pub use reach::{reach, Reach};

#[cfg(test)]
mod tests;
