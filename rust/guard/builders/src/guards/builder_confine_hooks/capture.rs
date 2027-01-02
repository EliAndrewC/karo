// A BUILDER'S CAPTURE OF A TERMINAL IS BOUNDED (S1070): `script` and `claude attach` are refused to a builder unless the command bounds
// them in time, in what they write and in what they are fed. Either runs until something ends it, and a live session's screen never ends.
// One such capture took 4.7 GB before memguard killed it, and every container beside it stood at their common cap.
//
// THE INPUT IS THE BOUND THAT HELD THE MEMORY: `script` queues its stdin for the program it runs. Fed `/dev/zero`, to hold the input open,
// it fills gigabytes in seconds, its output thrown away and a `timeout` set (`docs/process/BUILDER_MEMORY_WARNED/why.md`). So an endless
// input is refused whatever else is bounded, and the refusal names `sleep <n> |`, which holds the input open and writes nothing.
//
// - In time: a `timeout` before it, or before the command `script -c` runs, since `script` ends with that command.
// - In size: `script -o <size>` ends the session at the limit. Without it, its files and its own output each go to `/dev/null`, or the
//   output through `head -c`. `claude attach` keeps no file, so its output alone is asked.
//
// Not read: a capture inside a shell's `-c` string or a script file, a redirect on the brackets or the loop around one (refused as unbounded,
// or its endless input unseen), an endless input made by a group (`(sleep 1; yes) |`) or a `<(...)`, and how large a limit is. The escape,
// recorded: `BUILDER_CONFINE_OK`.

use karo_text::shape::shlex;
use karo_text::spelled::{command_at, name_of, names, options};
use karo_tree_walk::tree::{fed, shown};

use super::whole::keywords;

// The files that never end when read.
const ENDLESS: [&str; 4] = ["/dev/zero", "/dev/urandom", "/dev/random", "/dev/full"];

// The file that keeps nothing, and the name it goes by through the walk, which drops a redirect to it as no write: here that redirect is
// the bound.
const NULL: &str = "/dev/null";
const KEPT: &str = "/dev/NULL";

// `script`'s options that take a value, as letters and by their long names.
const VALUED: &str = "IOBTmcEo";
const LONG_VALUED: [(&str, char); 8] = [
    ("--log-in", 'I'),
    ("--log-out", 'O'),
    ("--log-io", 'B'),
    ("--log-timing", 'T'),
    ("--logging-format", 'm'),
    ("--command", 'c'),
    ("--echo", 'E'),
    ("--output-limit", 'o'),
];

// What a capture's command leaves unbounded.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Unbounded {
    pub(crate) time: bool,
    pub(crate) size: bool,
    pub(crate) input: bool,
}

// PROCESS: BUILDER_MEMORY_WARNED.endless_capture_refused
// What the first unbounded capture of `cmd` leaves unbounded; None where it runs none.
pub(crate) fn unbounded(cmd: &str) -> Option<Unbounded> {
    // the cheap screen: no word of the command is either program's
    let mut words = cmd.split(|c: char| !c.is_ascii_alphanumeric());
    if !words.any(|w| w == "script" || w == "attach") {
        return None;
    }
    let all = fed(&cmd.replace(NULL, KEPT));
    all.iter().enumerate().find_map(|(at, (seg, feeder))| {
        let reader = all.get(at + 1).filter(|(_, f)| f.as_ref() == Some(seg));
        let found = judged(
            &Call::read(seg)?,
            feeder.as_deref().and_then(Call::read).as_ref(),
            reader.and_then(|(r, _)| Call::read(r)).as_ref(),
        )?;
        (found != Unbounded::default()).then_some(found)
    })
}

// What the command `call` leaves unbounded, fed by `feeder` and read by `reader` through a pipe; None where it captures nothing.
fn judged(call: &Call, feeder: Option<&Call>, reader: Option<&Call>) -> Option<Unbounded> {
    let args = &call.words[(call.at + 1).min(call.words.len())..];
    let shown_to_nobody = call.out.as_deref() == Some(NULL) || reader.is_some_and(Call::cuts);
    let (time, size) = match call.program()? {
        "claude" if args.first().is_some_and(|w| w == "attach") => {
            if args.iter().any(|w| w == "--help" || w == "-h") {
                return None;
            }
            (call.timed(), shown_to_nobody)
        }
        "script" => {
            let s = Script::read(args)?;
            let inner = s.command.as_deref().and_then(Call::read);
            let time = call.timed() || inner.is_some_and(|c| c.timed());
            (
                time,
                s.limited || (shown_to_nobody && s.files.iter().all(|f| f == NULL)),
            )
        }
        _ => return None,
    };
    let endless = |file: &String| ENDLESS.contains(&file.as_str());
    let input = call.input.as_ref().is_some_and(endless)
        || feeder.is_some_and(|f| {
            f.program() == Some("yes")
                || f.input.as_ref().is_some_and(endless)
                || f.words.iter().any(endless)
        });
    Some(Unbounded {
        time: !time,
        size: !size,
        input,
    })
}

// One command: its words less its redirects, where its command word stands, and where its input and its output go.
struct Call {
    words: Vec<String>,
    at: usize,
    input: Option<String>,
    out: Option<String>,
}

impl Call {
    fn read(seg: &str) -> Option<Call> {
        let (mut words, mut input, mut out) = (Vec::new(), None, None);
        let mut rest = shlex(&shown(seg).replace(KEPT, NULL))?.into_iter();
        while let Some(w) = rest.next() {
            let Some((fd, op, file)) = redirect(&w) else {
                words.push(w);
                continue;
            };
            let file = if file.is_empty() {
                rest.next().unwrap_or_default()
            } else {
                file.to_owned()
            };
            match (fd, op) {
                ("" | "0", "<") => input = Some(file),
                ("" | "1" | "&", ">") => out = Some(file),
                _ => {}
            }
        }
        // `do`, `then` or `!` before it
        let own = keywords(&words);
        let at = own + command_at(&words[own..]);
        Some(Call {
            words,
            at,
            input,
            out,
        })
    }

    // The program it runs, None for a command of wrappers alone. A file of the tree's own that is named `script` is not the program.
    fn program(&self) -> Option<&str> {
        let word = self.words.get(self.at)?;
        let own =
            word.contains('/') && !word.starts_with("/usr/bin/") && !word.starts_with("/bin/");
        Some(name_of(word)).filter(|n| *n != "script" || !own)
    }

    // Whether a `timeout` stands before the program; a duration of 0 is none.
    fn timed(&self) -> bool {
        let before = &self.words[..self.at];
        before.iter().enumerate().any(|(i, w)| {
            let own = &before[i + 1..];
            names(w, "timeout")
                && own.get(options("timeout", own)).is_some_and(|d| {
                    let n = d.trim_end_matches(['s', 'm', 'h', 'd']).parse::<f64>();
                    n != Ok(0.0)
                })
        })
    }

    // Whether it passes on only so many bytes of what a pipe carries to it, then ends.
    fn cuts(&self) -> bool {
        self.program() == Some("head")
            && self
                .words
                .iter()
                .any(|w| w.starts_with("-c") || w.starts_with("--bytes"))
    }
}

// A redirect word's descriptor, its direction and the file written against it ("" where that is the next word); None for another word.
// A here-document and a here-string are an input that ends, and so is a descriptor copied (`2>&1`): each is a file of no name asked for.
fn redirect(word: &str) -> Option<(&str, &str, &str)> {
    let at = word.find(['<', '>'])?;
    let (fd, rest) = word.split_at(at);
    if fd != "&" && !fd.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (op, file) = rest.split_at(1);
    Some((fd, op, file.trim_start_matches(['<', '>', '|'])))
}

// What `script`'s own words ask of it.
#[derive(Default)]
struct Script {
    files: Vec<String>,
    command: Option<String>,
    limited: bool,
}

impl Script {
    // None for a call that only prints its help or version.
    fn read(args: &[String]) -> Option<Script> {
        let mut s = Script::default();
        let mut logged = false;
        let mut rest = args.iter();
        while let Some(w) = rest.next() {
            let (letter, value) = match w.strip_prefix("--") {
                Some("help" | "version") => return None,
                Some(_) => {
                    let (name, value) = w
                        .split_once('=')
                        .map_or((w.as_str(), None), |(n, v)| (n, Some(v)));
                    let Some((_, letter)) = LONG_VALUED.iter().find(|(n, _)| *n == name) else {
                        continue;
                    };
                    (*letter, value)
                }
                None if w.starts_with('-') => {
                    if w == "-h" || w == "-V" {
                        return None;
                    }
                    let Some(at) = w.find(|c| VALUED.contains(c)) else {
                        continue;
                    };
                    let (letter, value) = w[at..].split_at(1);
                    let letter = letter.chars().next()?;
                    (letter, Some(value).filter(|v| !v.is_empty()))
                }
                None => {
                    logged = true;
                    s.files.push(w.clone());
                    continue;
                }
            };
            let value = value.map(str::to_owned).or_else(|| rest.next().cloned());
            match letter {
                'c' => s.command = value,
                'o' => s.limited = value.is_some(),
                'I' | 'O' | 'B' | 'T' => {
                    logged |= letter != 'T';
                    s.files.extend(value);
                }
                _ => {}
            }
        }
        if !logged {
            // the file it writes where none is named
            s.files.push("typescript".to_owned());
        }
        Some(s)
    }
}

// The refusal of a capture that leaves `what` unbounded, with a bounded form that gives its program the terminal `claude attach` wants.
pub(crate) fn refusal(what: &Unbounded) -> String {
    let lacks: Vec<&str> = [
        (what.time, "no `timeout`"),
        (what.size, "no limit on what it writes"),
        (
            what.input,
            "an input that never ends, which `script` queues in memory",
        ),
    ]
    .into_iter()
    .filter_map(|(lacks, says)| lacks.then_some(says))
    .collect();
    format!(
        "BLOCKED (builder-confine): this terminal capture has {}, and one left so fills the memory every container shares. Bounded: \
         `sleep 20 | timeout 20 script -qfc \"<command>\" -o 1M <file> > /dev/null`, `claude attach <id>` being such a command; the `sleep` holds its input open, which `/dev/zero` never may. Another need: {}=\"<reason: 2+ words, 8+ characters>\" in \
         the command.",
        lacks.join(", "),
        super::TOKEN
    )
}
