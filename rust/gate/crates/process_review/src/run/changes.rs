// THE CHANGES OF OURS THAT DID NOT WORK OUT: how many were judged by the looks back at them, how many fell short, and what became of each
// (`make changes-short`, the daily review's fourth report). It reads what those looks and the trials of settings recorded on `staging`; it runs no command of
// theirs and judges no figure again.
//
// A change is a task, or a setting's trial, counted once in a span however many figures or looks it had. It fell short where a figure stands `missed`,
// `damage` or `small`, or was past its line until a later change mended it. Apart, and in no share: a miss that no agent has checked yet, a figure nobody
// could tell, and one past its line by chance or by something other than the change.
// PROCESS: PROCESS_REVIEWED_DAILY.short_changes_asked

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use karo_lane_facts::watch_filing::waiting;
use serde_json::Value;

use super::{Place, Settings};

// The seconds of a day.
// PROCESS: NONE - a unit
const DAY: f64 = 86_400.0;
// The characters of a title, a figure's words and a reader's words on it that a line holds.
// PROCESS: GUESS
const CUT: usize = 120;

// What a look said of one figure, or a setting's trial of its value.
struct Said {
    at: f64,
    look: String,
    // none where it is told apart; else whether it fell short
    short: Option<bool>,
    stands: &'static str,
    what: String,
    end: End,
}

// What became of a figure that fell short, the one to show first last.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum End {
    LetGo(String),
    Mended(String),
    Out(String),
    Open(String),
    Alone,
}

impl End {
    fn kind(&self) -> &'static str {
        match self {
            Self::LetGo(_) => "let go",
            Self::Mended(_) => "mended",
            Self::Out(_) => "taken out",
            Self::Open(_) => "open",
            Self::Alone => "open with no task",
        }
    }

    fn by(&self) -> &str {
        match self {
            Self::LetGo(w) | Self::Mended(w) | Self::Out(w) | Self::Open(w) => w,
            Self::Alone => "",
        }
    }
}

#[derive(Default)]
struct Change {
    landed: f64,
    rules: BTreeSet<String>,
    said: Vec<Said>,
}

// A task's file on `staging`: its title, and why it was withdrawn.
#[derive(Default)]
struct Task {
    title: String,
    withdrawn: String,
    closed: bool,
}

// What the tasks' files say: each task, those filed under each mark, those closed on `develop`, and the rules that stand there.
struct Tasks {
    all: BTreeMap<String, Task>,
    marks: BTreeMap<String, Vec<String>>,
    landed: BTreeSet<String>,
    filing: BTreeSet<String>,
    rules: BTreeSet<String>,
    // the words of a withdrawal and the outcome each tells of, the first that fits taken (`ends` of the settings)
    ends: Vec<(String, String)>,
}

fn text<'v>(v: &'v Value, name: &str) -> &'v str {
    v[name].as_str().unwrap_or_default()
}

fn cut(words: &str) -> String {
    let words = words.replace('\n', " ");
    if words.chars().count() <= CUT {
        return words;
    }
    words.chars().take(CUT).collect::<String>() + "..."
}

// A task as its file is named, where a record names it `503 T71`.
fn id(task: &str) -> String {
    match task.split_once(" T") {
        Some((f, n)) if f.parse::<u32>().is_ok() => format!("F{f}.T{n}"),
        _ => task.to_owned(),
    }
}

fn stem(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.strip_suffix(".md").unwrap_or(name)
}

// The folder of the decision in which `path` stands.
fn ident(path: &str) -> &str {
    let own = path.split("/measurements/").next().unwrap_or(path);
    let own = own.strip_suffix("/CLAUDE.md").unwrap_or(own);
    own.rsplit('/').next().unwrap_or(own)
}

// The lines of `git grep` at `rev`: each path with the line found there. Nothing found is an exit code to `git`, and no error here.
fn found(place: &Place<'_>, rev: &str, words: &[&str], at: &str) -> Vec<(String, String)> {
    let asked = [&["grep"], words, &[rev, "--", at]].concat();
    let out = (place.git)(&asked).unwrap_or_default();
    let split = |l: &str| {
        let (path, line) = l.strip_prefix(rev)?.strip_prefix(':')?.split_once(':')?;
        Some((path.to_owned(), line.to_owned()))
    };
    out.lines().filter_map(split).collect()
}

impl Tasks {
    fn read(place: &Place<'_>, set: &Settings) -> Self {
        let (staging, develop) = branches();
        let (specs, heads) = (set.text("specs"), "^(title|watch|withdrawn): ");
        let mut out = Self {
            all: BTreeMap::new(),
            marks: BTreeMap::new(),
            landed: BTreeSet::new(),
            filing: waiting(&place.common).into_iter().map(|f| f.mark).collect(),
            rules: BTreeSet::new(),
            ends: set.pairs("ends"),
        };
        for (path, line) in found(place, staging, &["-E", heads], specs) {
            let own = stem(&path);
            let task = out.all.entry(own.to_owned()).or_default();
            task.closed = path.contains("/closed/");
            let (head, said) = line.split_once(": ").unwrap_or_default();
            let said = karo_records::features::task_file::unquoted(said);
            match head {
                "title" => task.title = said.to_owned(),
                "withdrawn" => task.withdrawn = said.to_owned(),
                _ => out
                    .marks
                    .entry(said.to_owned())
                    .or_default()
                    .push(own.to_owned()),
            }
        }
        for (path, _) in found(place, develop, &["-E", "^(watch|title): "], specs) {
            if path.contains("/closed/") {
                out.landed.insert(stem(&path).to_owned());
            }
        }
        for (path, line) in found(
            place,
            develop,
            &["-E", "^- `[a-z0-9_]+`"],
            set.text("cards"),
        ) {
            let rule = line.split('`').nth(1).unwrap_or_default();
            out.rules.insert(format!("{}.{rule}", ident(&path)));
        }
        out
    }

    // What became of the miss filed under `mark`, at the change `task` to `rule`.
    fn end(&self, mark: &str, task: &str, rule: &str) -> End {
        let removal = format!("the daily review, {task} taken out");
        let filed = |mark: &str| {
            let all = self.marks.get(mark).into_iter().flatten();
            all.map(|t| self.of_task(t, rule, &mut BTreeSet::new()))
        };
        // a removal that was withdrawn took nothing out, whatever its reason says
        let mut removals = self.marks.get(&removal).into_iter().flatten();
        if let Some(t) = removals.find(|t| self.done(t)) {
            return End::Out(t.clone());
        }
        let all: Vec<End> = filed(mark).chain(filed(&removal)).collect();
        if let Some(open) = all.iter().find(|e| matches!(e, End::Open(_))) {
            return open.clone();
        }
        if self.filing.contains(mark) {
            return End::Open("its task is being filed".to_owned());
        }
        all.into_iter().max().unwrap_or(End::Alone)
    }

    // Whether the task `t` landed its work: closed on both branches, and not withdrawn.
    fn done(&self, t: &str) -> bool {
        let own = self.all.get(t);
        own.is_some_and(|o| o.closed && o.withdrawn.is_empty()) && self.landed.contains(t)
    }

    // What became of a miss that the task `t` holds. One withdrawn says it in its reason; where that names the task that carries the case, by that one.
    fn of_task<'t>(&'t self, t: &'t str, rule: &str, seen: &mut BTreeSet<&'t str>) -> End {
        let Some(task) = self.all.get(t).filter(|_| seen.insert(t)) else {
            return End::LetGo(format!("{t}, which no file holds or which names itself"));
        };
        if task.withdrawn.is_empty() {
            return if !task.closed {
                End::Open(t.to_owned())
            } else if !self.landed.contains(t) {
                End::Open(format!("{t}, handed in"))
            } else if self.rules.contains(rule) {
                End::Mended(t.to_owned())
            } else {
                End::Out(t.to_owned())
            };
        }
        let why = task.withdrawn.as_str();
        let said = format!("{t}: {}", cut(why));
        for (words, end) in &self.ends {
            if let Some((before, after)) = words.split_once("{task}") {
                if let Some(carrier) = self.carrier(why, before, after) {
                    return self.of_task(carrier, rule, seen);
                }
            } else if why.contains(words.as_str()) {
                return match end.as_str() {
                    "mended" => End::Mended(said),
                    "taken out" => End::Out(said),
                    _ => End::LetGo(said),
                };
            }
        }
        End::LetGo(said)
    }

    // The task that stands in `why` between the words `before` and `after`.
    fn carrier(&self, why: &str, before: &str, after: &str) -> Option<&str> {
        let own = why.split(|c: char| !c.is_alphanumeric() && c != '.');
        let own = own.map(|w| w.trim_end_matches('.'));
        let stands = |w: &&str| why.contains(&format!("{before}{w}{after}"));
        let known = own.filter_map(|w| self.all.get_key_value(w));
        known.map(|(id, _)| id.as_str()).find(stands)
    }

    fn title(&self, task: &str) -> String {
        self.all
            .get(task)
            .map_or_else(String::new, |t| cut(&t.title))
    }

    // The tasks that the daily review filed.
    fn reviewed(&self) -> BTreeSet<&String> {
        let own = self
            .marks
            .iter()
            .filter(|(m, _)| m.starts_with("the daily review, "));
        own.flat_map(|(_, t)| t).collect()
    }
}

// The branches whose records and whose landed tasks are read.
fn branches() -> (&'static str, &'static str) {
    (
        karo_project::text("{branches.staging}"),
        karo_project::text("{branches.develop}"),
    )
}

// The figure `name` of the look `r`, in words: its value, its line and what its reader wrote.
fn worded(name: &str, f: &Value) -> String {
    let line = match (&f["above"], &f["below"]) {
        (Value::Null, Value::Null) => cut(text(f, "by_hand")),
        (Value::Null, b) => format!("`make {}`, below {b} is a miss", text(f, "target")),
        (a, _) => format!("`make {}`, above {a} is a miss", text(f, "target")),
    };
    let how = match text(f, "how") {
        "" => String::new(),
        how => format!(" - its reader: {}", cut(how)),
    };
    let value = if f["mended"].is_object() {
        &f["mended"]["value"]
    } else {
        &f["value"]
    };
    format!("figure `{name}` was {value} ({line}){how}")
}

// The looks recorded, by their tasks.
fn looked(place: &Place<'_>, set: &Settings, tasks: &Tasks, out: &mut BTreeMap<String, Change>) {
    let (staging, _) = branches();
    for (path, line) in found(place, staging, &["-F", "\"look\""], set.text("looks")) {
        let Ok(r) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let (named, bare) = (text(&r, "task"), text(&r, "rule"));
        let rule = if bare.contains('.') {
            bare.to_owned()
        } else {
            format!("{}.{bare}", ident(&path))
        };
        let time = |v: &Value| v.as_str().and_then(karo_os::iso::parse);
        let task = id(named);
        let change = out.entry(task.clone()).or_default();
        change.landed = change.landed.max(time(&r["start"]).unwrap_or_default());
        for (name, f) in r["figures"].as_object().into_iter().flatten() {
            let (short, stands) = match text(f, "stands") {
                "missed" | "damage" if f["checked"] == false => {
                    (None, "a miss no agent has checked yet")
                }
                "missed" | "damage" => (Some(true), "missed"),
                "small" => (Some(true), "small"),
                "good" if f["mended"].is_object() => (Some(true), "missed"),
                "good" => (Some(false), "good"),
                "cannottell" => (None, "nobody could tell"),
                "chance" => (None, "past its line by chance"),
                "other" => (None, "past its line, not by the change's doing"),
                _ => continue,
            };
            let end = if f["mended"].is_object() {
                End::Mended(text(&f["mended"], "by").to_owned())
            } else if stands == "small" {
                End::LetGo("too small for a task".to_owned())
            } else {
                tasks.end(&format!("look {named} {rule} {name}"), &task, &rule)
            };
            change.rules.insert(rule.clone());
            change.said.push(Said {
                at: time(&f["read"])
                    .or_else(|| time(&r["utc"]))
                    .unwrap_or_default(),
                look: format!("look {}", r["look"]),
                short,
                stands,
                what: worded(name, f),
                end,
            });
        }
    }
}

// The settings' trials recorded, each a change of its own.
fn tried(place: &Place<'_>, set: &Settings, out: &mut BTreeMap<String, Change>) {
    let (staging, _) = branches();
    let all = (place.git)(&["show", &format!("{staging}:{}", set.text("trials"))]);
    let all = all.unwrap_or_default();
    let all: Vec<Value> = all
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    let time = |r: &Value, name: &str| karo_os::iso::parse(text(r, name)).unwrap_or_default();
    for r in &all {
        let word = text(r, "word");
        let (short, stands) = match word {
            "BETTER" => (Some(false), "good"),
            "WORSE" | "THE SAME" => (Some(true), "missed"),
            w if w.starts_with("CANNOT TELL") => (None, "nobody could tell"),
            _ => continue,
        };
        let (setting, from, to) = (text(r, "setting"), text(r, "from"), text(r, "to"));
        let later = all
            .iter()
            .filter(|l| l["setting"] == r["setting"] && time(l, "set") > time(r, "set"))
            .max_by(|a, b| time(a, "set").total_cmp(&time(b, "set")));
        let end = match later.map(|l| text(l, "to")) {
            Some(now) if now == from => End::Out(format!("it is {from} again")),
            Some(now) if now != to => End::Mended(format!("it was set to {now}")),
            _ => End::Alone,
        };
        let change = Change {
            landed: time(r, "set"),
            rules: BTreeSet::from([format!("the setting {setting}")]),
            said: vec![Said {
                at: time(r, "looked"),
                look: "a setting's trial".to_owned(),
                short,
                stands,
                what: format!("from {from} to {to}: {word}"),
                end,
            }],
        };
        out.insert(text(r, "trial").to_owned(), change);
    }
}

// A span of time: its name, and what was judged in it.
struct Span<'c> {
    from: f64,
    to: f64,
    all: &'c BTreeMap<String, Change>,
}

impl<'c> Span<'c> {
    fn said(&self, c: &'c Change) -> impl Iterator<Item = &'c Said> {
        let (from, to) = (self.from, self.to);
        c.said.iter().filter(move |s| s.at > from && s.at <= to)
    }

    // The changes judged in it that `of` takes, those of them that fell short, and how many of these by small misses alone.
    fn counted(&self, of: &dyn Fn(&String) -> bool) -> (usize, Vec<&'c String>, usize) {
        let all = self.all.iter().filter(|(t, _)| of(t));
        let (mut judged, mut small, mut short) = (0, 0, Vec::new());
        for (task, c) in all {
            judged += usize::from(self.said(c).any(|s| s.short.is_some()));
            let misses: Vec<&Said> = self.said(c).filter(|s| s.short == Some(true)).collect();
            if !misses.is_empty() {
                short.push(task);
                small += usize::from(misses.iter().all(|s| s.stands == "small"));
            }
        }
        (judged, short, small)
    }
}

#[allow(
    clippy::cast_precision_loss,
    reason = "the count is far under 2^52, shown rounded"
)]
fn percent(part: usize, of: usize) -> f64 {
    100.0 * part as f64 / of.max(1) as f64
}

// What each task took, in tokens and minutes, by the usage log; and the tokens of all those whose lines are after `from`. A later line of a task may
// hold a part of an earlier again, so its largest counts.
pub(super) fn spent(place: &Place<'_>, from: f64) -> (BTreeMap<String, (u64, f64)>, u64) {
    let log = std::fs::read(place.common.join(super::landed::USAGE)).unwrap_or_default();
    let log = String::from_utf8_lossy(&log);
    let (mut each, mut late) = (BTreeMap::new(), BTreeMap::new());
    for r in log
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
    {
        let Some(tokens) = r["tokens"]["total"].as_u64() else {
            continue;
        };
        let minutes = r["minutes"]["wall"].as_f64().unwrap_or_default();
        for task in super::words(&r["tasks"]) {
            let task = id(&format!("{} {task}", text(&r, "feature")));
            let task = task.rsplit(' ').next().unwrap_or_default().to_owned();
            let had: &mut (u64, f64) = each.entry(task.clone()).or_default();
            *had = (had.0.max(tokens), had.1.max(minutes));
            if karo_os::iso::parse(text(&r, "utc")) > Some(from) {
                let had: &mut u64 = late.entry(task).or_default();
                *had = (*had).max(tokens);
            }
        }
    }
    (each, late.values().sum())
}

// One row of the table: how many were judged in `span`, how many fell short, and the same of the tasks the review filed.
fn row(name: &str, span: &Span<'_>, own: &BTreeSet<&String>) -> String {
    let (n, short, small) = span.counted(&|_| true);
    let (own_n, own_short, _) = span.counted(&|t| own.contains(t));
    format!(
        "{name} | {n} | {} | {:.1} | {small} | {own_n} | {} | {:.1}\n",
        short.len(),
        percent(short.len(), n),
        own_short.len(),
        percent(own_short.len(), own_n)
    )
}

// How far the share moved between two spans, beside twice the standard error of such a difference.
fn moved(now: (usize, usize), before: (usize, usize)) -> String {
    if now.0 == 0 || before.0 == 0 {
        return "One of the two spans has nothing judged, so the shares cannot be set side by side.\n".to_owned();
    }
    #[allow(
        clippy::cast_precision_loss,
        reason = "the count is far under 2^52, shown rounded"
    )]
    let error = {
        let p = (now.1 + before.1) as f64 / (now.0 + before.0) as f64;
        200.0 * (p * (1.0 - p) * (1.0 / now.0 as f64 + 1.0 / before.0 as f64)).sqrt()
    };
    let by = percent(now.1, now.0) - percent(before.1, before.0);
    let higher = if by > error {
        "HIGHER by more than chance gives"
    } else {
        "not higher by more than chance gives"
    };
    format!("Against the days before the share moved by {by:+.1} in 100; twice the standard error of that is {error:.1}: {higher}.\n")
}

// How many of each, the most first.
fn tally<'w>(all: impl Iterator<Item = &'w str>) -> String {
    let mut by: BTreeMap<&str, usize> = BTreeMap::new();
    for w in all {
        *by.entry(w).or_default() += 1;
    }
    let mut by: Vec<_> = by.into_iter().collect();
    by.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    let each: Vec<String> = by.iter().map(|(w, n)| format!("{n} {w}")).collect();
    if each.is_empty() {
        "none".to_owned()
    } else {
        each.join(", ")
    }
}

// `make changes-short`: the changes judged up to `now`; those landed since `since` alone, in one span, where it is given.
//
// # Errors
// The settings could not be read, or `since` is no time.
pub fn report(place: &Place<'_>, now: f64, since: &str) -> Result<String, String> {
    let set = Settings::read(&place.tree)?;
    let set = set.part("changes");
    let tasks = Tasks::read(place, &set);
    let mut all = BTreeMap::new();
    looked(place, &set, &tasks, &mut all);
    tried(place, &set, &mut all);
    let (days, before) = (set.number("days"), set.number("days-before"));
    let (mut from, mut name) = (now - days * DAY, format!("the last {days} days"));
    if !since.is_empty() {
        from = karo_os::iso::parse(since).ok_or_else(|| format!("SINCE={since} is no time"))?;
        all.retain(|_, c| c.landed >= from);
        name = format!("landed since {since}");
    }
    let span = |from, to| Span {
        from,
        to,
        all: &all,
    };
    let main = span(from, now);
    let own = tasks.reviewed();
    let (judged, short, _) = main.counted(&|_| true);
    if judged == 0 {
        return Ok(format!("no change was judged, {name}\nNUMBER 0.0\n"));
    }
    let share = percent(short.len(), judged);
    let mut out = format!("# The changes to our process that fell short: {} of {judged} judged, {share:.1} in 100, {name}\n\nspan | judged | fell short | in 100 | of those, by small misses alone | filed by this review | of those, fell short | in 100\n", short.len());
    if since.is_empty() {
        out += &row("the last day", &span(now - DAY, now), &own);
    }
    out += &row(&name, &main, &own);
    if since.is_empty() {
        let first = all.values().flat_map(|c| &c.said).map(|s| s.at);
        let first = first.fold(from, f64::min);
        let had = ((from - first) / DAY).min(before);
        let old = span(from - before * DAY, from);
        out += &row(
            &format!("the {before} days before, {had:.1} of them on record"),
            &old,
            &own,
        );
        let (n, past, _) = old.counted(&|_| true);
        out += &moved((judged, short.len()), (n, past.len()));
    }
    fell_short(place, &tasks, &all, &short, &main, from, &mut out);
    let _ = writeln!(out, "\nNUMBER {share:.1}");
    Ok(out)
}

// Who saw each task of `short` fall short and what became of it, then each with what it and its mends took since `from`.
fn fell_short(
    place: &Place<'_>,
    tasks: &Tasks,
    all: &BTreeMap<String, Change>,
    short: &[&String],
    main: &Span<'_>,
    from: f64,
    out: &mut String,
) {
    let misses = |task: &String| {
        let c = &all[task];
        main.said(c).filter(|s| s.short == Some(true))
    };
    let apart = all.values().flat_map(|c| main.said(c));
    let apart = apart.filter(|s| s.short.is_none()).map(|s| s.stands);
    let ends: Vec<(&String, &End)> = short
        .iter()
        .filter_map(|t| Some((*t, misses(t).map(|s| &s.end).max()?)))
        .collect();
    let looks = short.iter().flat_map(|t| {
        let looks: BTreeSet<&str> = misses(t).map(|s| s.look.as_str()).collect();
        looks
    });
    let _ = write!(
        out,
        "Fell short at: {} (a change at two looks counts at both).\nWhat became of them: {}.\nApart, in no share, by figure: {}.\n\n",
        tally(looks),
        tally(ends.iter().map(|(_, e)| e.kind())),
        tally(apart)
    );
    let (each, total) = spent(place, from);
    for (n, (task, end)) in ends.iter().enumerate() {
        let c = &all[*task];
        let mut whats: Vec<&Said> = misses(task).collect();
        // the newest look at a figure says all that an older one did
        whats.reverse();
        let mut seen = BTreeSet::new();
        whats.retain(|s| seen.insert(s.what.split(" was ").next()));
        let whats: Vec<String> = whats
            .iter()
            .map(|s| format!("{}, {}: {}", s.look, s.stands, s.what))
            .collect();
        let mut of: BTreeSet<&str> = misses(task)
            .map(|s| s.end.by().split([',', ' ']).next().unwrap_or_default())
            .collect();
        of.insert(task);
        let took = of.iter().filter_map(|t| each.get(*t));
        let (tokens, minutes) = took.fold((0, 0.0), |a, t| (a.0 + t.0, a.1 + t.1));
        #[allow(
            clippy::cast_precision_loss,
            reason = "the count is far under 2^52, shown rounded"
        )]
        let (millions, part) = (
            tokens as f64 / 1e6,
            100.0 * tokens as f64 / total.max(1) as f64,
        );
        let rules: Vec<&str> = c.rules.iter().map(String::as_str).collect();
        let by = match end.by() {
            "" => String::new(),
            by => format!(" ({by})"),
        };
        let _ = writeln!(
            out,
            "- **L{}. {task}** {}; {}; {}; {}{by}; it and its mends took {millions:.1} million tokens and {minutes:.0} min, {part:.2}{}",
            n + 1,
            tasks.title(task),
            rules.join(", "),
            whats.join("; "),
            end.kind().to_uppercase(),
            super::said::OF_DAYS
        );
    }
}
