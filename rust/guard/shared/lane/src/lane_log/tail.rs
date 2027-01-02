// The logs read once, then only their appended bytes. A long-lived process that turns this on ([`enable`], which the lane's runners call at
// their start) keeps the lane's and the pool's logs ([`KEPT_LOGS`]) parsed in memory, with each file's identity and the offset read to.
// Each later reading, from any of its threads ([`super::lines_of`], [`super::lines_with`], [`super::kept::lines_kept`] or [`rows`]), reads
// and parses only the bytes appended since. A runner reads both logs many times a poll; whole reads kept more than a core busy, and cost
// more as the logs grew.
//
// It is off by default. A short-lived process (a guard, `make lane`) reads each log a few times and exits, so a kept copy beside the one
// its caller holds would only raise its peak memory; there every reading parses the whole file, but for a short log ([`whole`]).
//
// How a rewritten file, a missing one and a writer mid-line are read is [`super::follow`]'s: such a file is parsed again from its start, a
// missing one drops what was kept, and an unended last line is parsed into that reading alone.
//
// Each object is kept at its own size ([`exact`]), and an append adds to the rows its readers hold, not to a copy of them ([`shelf`]).
//
// A hand-in's `built_on`, the commits its base held, is kept beside the rows and not in them ([`Built`]): those lists were 27 of the pool's
// log's 33 MB, each `done` line naming most of the commits the one before it named (2026-12-24). [`super::lines_of`] puts it back in the
// objects it copies; the token readers' objects come without it, and [`Rows::built_on`] gives it for a row of [`rows`]. The pool's log
// carries no such list since ([`super::built`]): only its older lines do.
//
// A few other long lists are kept so too, and a runner's rows lack the old lines of finished checks and settled tasks ([`slim`]).
//
// The kept rows are most of a runner's memory, so a runner about to wait minutes on a check, with nothing reading the logs meanwhile, drops
// them ([`release`]); its next reading parses the files whole once.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use memchr::memmem::Finder;
use serde_json::{Map, Value};

use super::follow::Mark;
use shelf::Shelved;

pub mod grown;
mod shelf;
mod slim;

// Whether this process keeps its logs parsed ([`enable`]).
#[cfg(not(test))]
static ON: AtomicBool = AtomicBool::new(false);

// In this crate's test build the switch is the thread's own, so that a test which turns it on leaves alone the tests that run beside it.
#[cfg(test)]
thread_local! {
    // PROCESS: NONE (a test build's switch)
    static ON: AtomicBool = const { AtomicBool::new(false) };
}

// The field of a hand-in's `done` line that names the commits its base held.
const BUILT_ON: &str = "built_on";

// What is kept of each file read while on, by its path.
static KEPT: Mutex<BTreeMap<PathBuf, Kept>> = Mutex::new(BTreeMap::new());

// A file's objects in order, and what stands beside them; a slice of the objects by `Deref`. A clone shares both.
#[derive(Clone)]
pub struct Rows {
    values: Shelved,
    built: Arc<Built>,
    // The kept log these are the first rows of, the same one until it is parsed from its start again; none for rows that are not kept.
    log: Option<Arc<()>>,
    // Whether the last of them is the log's unended line, which the next reading may have otherwise.
    unended: bool,
}

// The lists taken out of the rows, by row and field (`built_on` and [`slim::LISTS`]'): each name's text once, and a list as its names'
// numbers.
#[derive(Debug, Clone, Default)]
struct Built {
    of: HashMap<(usize, &'static str), Box<[u32]>>,
    names: Vec<Box<str>>,
    at: HashMap<Box<str>, u32>,
}

impl Built {
    // `list` kept as row `row`'s `field`.
    fn add(&mut self, row: usize, field: &'static str, list: &[impl AsRef<str>]) {
        let ids = list.iter().map(|c| self.id(c.as_ref())).collect();
        self.of.insert((row, field), ids);
    }

    // The number of name `c`, given it here where it has none.
    fn id(&mut self, c: &str) -> u32 {
        if let Some(id) = self.at.get(c) {
            return *id;
        }
        let next = u32::try_from(self.names.len()).unwrap_or(u32::MAX);
        self.names.push(c.into());
        self.at.insert(c.into(), next);
        next
    }

    // Row `row`'s `field`, where it was taken.
    fn of(&self, row: usize, field: &'static str) -> Option<Vec<&str>> {
        let ids = self.of.get(&(row, field))?.iter();
        Some(ids.map(|i| &*self.names[*i as usize]).collect())
    }
}

// The object of the log's line `line`, at its own size, and the list taken out of it ([`apart`]); none for a line that is no object.
pub(super) fn object(line: &str) -> Option<(Value, Option<Vec<&str>>)> {
    apart(line).or_else(|| {
        let v = serde_json::from_str::<Value>(line).ok()?;
        v.is_object().then(|| (exact(v), None))
    })
}

// A `done` line's object without its `built_on`, and that list; none for any other line, or a list of anything but commits. The list is cut
// out of the text and the rest parsed, since a list parsed as the line's own is over a thousand allocations made to be freed.
fn apart(line: &str) -> Option<(Value, Option<Vec<&str>>)> {
    const KEY: &str = "\"built_on\"";
    let after = line.find(KEY)? + KEY.len();
    let open = after + line[after..].find('[')?;
    let close = open + line[open..].find(']')? + 1;
    let list: Vec<&str> = serde_json::from_str(&line[open..close]).ok()?;
    if !list
        .iter()
        .all(|c| c.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        return None;
    }
    let text = format!("{}[]{}", &line[..open], &line[close..]);
    let mut v = serde_json::from_str::<Value>(&text).ok()?;
    let done = v
        .as_object_mut()
        .filter(|o| o.get("event").is_some_and(|e| e == "done"))?;
    // the list cut out was the object's own, no deeper one's
    done.get("built_on")?.as_array().filter(|a| a.is_empty())?;
    done.shift_remove("built_on");
    Some((exact(v), Some(list)))
}

// `v` with each of its objects and lists at its own size. A parsed object has room for 7 or 14 keys at 104 bytes each, whatever it holds,
// which was about a third of what the kept logs took.
#[must_use]
pub fn exact(v: Value) -> Value {
    match v {
        Value::Object(o) => {
            let mut own = Map::with_capacity(o.len());
            own.extend(o.into_iter().map(|(k, v)| (k, exact(v))));
            Value::Object(own)
        }
        Value::Array(a) => {
            let mut own = Vec::with_capacity(a.len());
            own.extend(a.into_iter().map(exact));
            Value::Array(own)
        }
        plain => plain,
    }
}

// Objects read some other way, as a test's are: each as it is.
impl From<Vec<Value>> for Rows {
    fn from(values: Vec<Value>) -> Self {
        Self {
            values: values.into(),
            built: Arc::default(),
            log: None,
            unended: false,
        }
    }
}

impl Default for Rows {
    fn default() -> Self {
        Vec::new().into()
    }
}

impl std::fmt::Debug for Rows {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl std::ops::Deref for Rows {
    type Target = [Value];
    fn deref(&self) -> &[Value] {
        &self.values
    }
}

impl Rows {
    // Row `row`'s object as its line has it, copied.
    fn object(&self, row: usize) -> Value {
        let mut v = self.listed(row).into_owned();
        if let Some(list) = self.built.of(row, BUILT_ON) {
            v[BUILT_ON] = list.into();
        }
        v
    }

    // Row `row`'s object with the lists of [`slim::LISTS`] it had, a hand-in's `built_on` left out; copied only where it had one.
    fn listed(&self, row: usize) -> Cow<'_, Value> {
        let mut v = Cow::Borrowed(&self.values[row]);
        for (_, _, field) in slim::LISTS {
            if let Some(list) = self.built.of(row, field) {
                v.to_mut()[field] = list.into();
            }
        }
        v
    }

    // The words of row `row`'s list `field`, whether it stands in the row or beside it ([`slim::LISTS`]); none where it has none.
    #[must_use]
    pub fn list(&self, row: usize, field: &'static str) -> Vec<&str> {
        self.built.of(row, field).unwrap_or_else(|| {
            let list = self.values[row][field].as_array();
            list.into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect()
        })
    }

    // The commits that row `row`, a hand-in's `done` line, says its base held (`built_on`); none for a line that names none.
    #[must_use]
    pub fn built_on(&self, row: usize) -> Vec<&str> {
        self.list(row, BUILT_ON)
    }

    // The numbers from `from` on of the rows holding one of `tokens`, in order. A row is written out again to be searched, since its line's
    // text is not kept: `serde_json` writes each key and value a token quotes as the log's writers do, so no line [`super::lines_with`]
    // keeps is missed.
    fn holding(&self, tokens: &[&str], from: usize) -> Vec<usize> {
        let (mut text, tokens) = (Vec::new(), Tokens::of(tokens));
        let mut holds = |v: &Value| {
            text.clear();
            let _ = serde_json::to_writer(&mut text, v);
            tokens.held(&text)
        };
        (from..self.len())
            .filter(|i| holds(&self.listed(*i)))
            .collect()
    }
}

// Some tokens searched for in many texts, made ready once: a search made anew for each line and token was most of the work of a sweep, whose
// lines are tens of thousands and whose tokens may be a hundred commits.
pub(super) struct Tokens<'a>(Vec<Finder<'a>>);

impl<'a> Tokens<'a> {
    pub(super) fn of(tokens: &[&'a str]) -> Self {
        Self(tokens.iter().map(|t| Finder::new(*t)).collect())
    }

    // Whether `text` holds one of them.
    pub(super) fn held(&self, text: &[u8]) -> bool {
        self.0.iter().any(|t| t.find(text).is_some())
    }
}

// One file's kept reading: how far it was read, and its complete lines' rows.
#[derive(Default)]
struct Kept {
    mark: Mark,
    rows: Arc<Rows>,
    // By the tokens asked for: how many of the rows were searched, and those that hold one. A sweep asks the same few sets many times
    // over tens of megabytes, so only the rows added since are searched again. At most [`SETS`] stand.
    holding: HashMap<Vec<String>, (usize, Vec<usize>)>,
}

// The token sets whose rows are kept of one log. The readers' own are a few dozen constants, but some name a repair or a commit, and in a
// runner that lives for days those would pile up. GUESS: a knob.
// PROCESS: GUESS
const SETS: usize = 64;

// Keeps this process's logs parsed from now on: for the lane's runners, whose steps and sweeps read the same logs every poll.
pub fn enable() {
    #[cfg(not(test))]
    ON.store(true, Ordering::Relaxed);
    #[cfg(test)]
    ON.with(|on| on.store(true, Ordering::Relaxed));
}

// Whether [`enable`] was called in this process.
#[must_use]
pub fn on() -> bool {
    #[cfg(not(test))]
    return ON.load(Ordering::Relaxed);
    #[cfg(test)]
    ON.with(|on| on.load(Ordering::Relaxed))
}

// The rows kept of the logs under `common` dropped, for a wait of minutes no reader of them runs beside: the next reading parses its
// file whole. A log some reader still holds stays kept, since dropping it here frees nothing and would cost a second copy.
pub fn release(common: &Path) {
    KEPT.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .retain(|file, k| !file.starts_with(common) || Arc::strong_count(&k.rows) > 1);
}

// The logs kept: the lane's and the pool's, which every poll reads and each writer only appends to. Any other file is read whole, so that
// one which a writer rewrites in place is never read stale.
// The hand-ins' lists stand third: a runner asks them at each poll that reads what a hand-in was built on.
pub const KEPT_LOGS: &[&str] = &[
    karo_text::names::LANE_LOG,
    karo_text::names::POOL_LOG,
    karo_text::names::POOL_BUILT,
];

// Whether `file` is read through the kept rows: the switch on and `file` one of [`KEPT_LOGS`] by its name.
fn kept_here(file: &Path) -> bool {
    on() && file
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| KEPT_LOGS.contains(&n))
}

// `file`'s objects in order, shared and not copied: while on, the kept rows (copied only where the file has an unended last line);
// while off, the whole file parsed. Empty for a missing file.
#[must_use]
pub fn rows(file: &Path) -> Arc<Rows> {
    if !kept_here(file) {
        return whole(file);
    }
    let (rows, unended) = read(file);
    with_last(rows, &unended)
}

// `rows` and the object of the log's unended last line `unended`: `rows` themselves where it holds none.
fn with_last(rows: Arc<Rows>, unended: &str) -> Arc<Rows> {
    let Some((last, list)) = object(unended) else {
        return rows;
    };
    let mut built = Arc::clone(&rows.built);
    if let Some(list) = list {
        Arc::make_mut(&mut built).add(rows.len(), BUILT_ON, &list);
    }
    let mut values = Vec::with_capacity(rows.len() + 1);
    values.extend_from_slice(&rows);
    values.push(last);
    Arc::new(Rows {
        values: values.into(),
        built,
        log: rows.log.clone(),
        unended: true,
    })
}

// The most bytes of a log that [`whole`] keeps parsed: a log that [`super::parse_lines`] parses on one thread. A longer one, as a working
// clone's are, would hold megabytes for a process that reads it a few times.
// PROCESS: GUESS
const SHORT: usize = 2 * super::PART_BYTES;

thread_local! {
    // The last text [`whole`] read of each of [`KEPT_LOGS`], where it was a short one, and its rows.
    static LAST: RefCell<[(String, Arc<Rows>); 3]> = RefCell::default();
}

// While off, `file`'s objects in order, the file read whole at every call. A short log's rows are kept for the text they came from: the
// same text gives them again, and a text that begins with it has only the rest parsed. The text itself is compared, so a log rewritten
// in place is never read stale. A long log is read a step at a time as the kept rows are, its text never held whole and a hand-in's
// `built_on` beside its row.
fn whole(file: &Path) -> Arc<Rows> {
    let log = KEPT_LOGS.iter().position(|n| file.ends_with(n));
    if log.is_some() && std::fs::metadata(file).is_ok_and(|m| m.len() >= SHORT as u64) {
        let mut rows = Arc::default();
        let read = grown(&mut Mark::default(), &mut rows, file);
        // no later reading adds to these
        let rows = Arc::new(Rows {
            log: None,
            ..Arc::unwrap_or_clone(rows)
        });
        return with_last(rows, &read.unwrap_or_default().1);
    }
    let text = std::fs::read_to_string(file).unwrap_or_default();
    let Some(log) = log.filter(|_| text.len() < SHORT) else {
        return Arc::new(super::parse_lines(&text).into());
    };
    LAST.with_borrow_mut(|last| {
        let (was, rows) = &mut last[log];
        if *was != text {
            // an unended last line may have grown since, so its text is no start to add to
            if !(was.ends_with('\n') && text.starts_with(was.as_str())) {
                was.clear();
                *rows = Arc::default();
            }
            let added = super::parse_lines(&text[was.len()..]);
            let own = Arc::unwrap_or_clone(std::mem::take(rows));
            *rows = Arc::new(Rows {
                values: own.values.with(added),
                built: own.built,
                log: None,
                unended: false,
            });
            *was = text;
        }
        Arc::clone(rows)
    })
}

// What tells the old lines of `file` that a runner's rows lack ([`slim`]), by the log as it is now.
pub(super) fn old_lines(file: &Path) -> karo_base::kept_file::Out {
    let mut cut = slim::Cut::of(file);
    Box::new(move |line: &[u8]| {
        let old = |v| cut.as_mut().is_some_and(|c| c.out(&v));
        serde_json::from_slice(line).is_ok_and(old)
    })
}

// The name of the rule [`old_lines`] goes by, a hash of its text: a changed rule is told of a log afresh.
pub(super) fn old_lines_rule() -> String {
    let text = concat!(
        include_str!("tail/slim.rs"),
        include_str!("tail/slim/settled.rs")
    );
    format!("old-lines-{}", karo_base::kept_file::fnv(text.as_bytes()))
}

// While on, [`super::lines_of`]'s reading of `file`: its objects in order, copied out of the kept rows; None while off.
pub(super) fn lines(file: &Path) -> Option<Vec<Value>> {
    kept_here(file).then(|| {
        let rows = rows(file);
        (0..rows.len()).map(|i| rows.object(i)).collect()
    })
}

// While on, [`super::lines_with`]'s reading of `file`: the objects whose line holds one of `tokens`, each `done`
// line's without its `built_on`, which no such reader asks for; None while off.
pub(super) fn lines_holding(file: &Path, tokens: &[&str]) -> Option<Vec<Value>> {
    kept_here(file).then(|| {
        let (rows, unended) = read(file);
        let at = held_rows(file, &rows, tokens);
        let last = Some(unended).filter(|l| Tokens::of(tokens).held(l.as_bytes()));
        let last = last.and_then(|l| Some(object(&l)?.0));
        at.into_iter()
            .map(|i| rows.listed(i).into_owned())
            .chain(last)
            .collect()
    })
}

// The numbers of the rows of `rows`, just read of `file`, that hold one of `tokens`: from what is kept of them, only the rows added
// since searched, or all of `rows` searched where another thread's reading has replaced them meanwhile.
fn held_rows(file: &Path, rows: &Arc<Rows>, tokens: &[&str]) -> Vec<usize> {
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    let entry = kept.get_mut(file).filter(|k| Arc::ptr_eq(&k.rows, rows));
    let Some(entry) = entry else {
        return rows.holding(tokens, 0);
    };
    let set: Vec<String> = tokens.iter().map(|t| (*t).to_owned()).collect();
    if entry.holding.len() >= SETS && !entry.holding.contains_key(&set) {
        entry.holding.clear();
    }
    let (searched, held) = entry.holding.entry(set).or_default();
    held.extend(rows.holding(tokens, *searched));
    *searched = rows.len();
    held.clone()
}

// `file`'s kept rows brought up to its end, and the text of its unended last line ("" for none): only the bytes past what was read before
// are read, or the whole file where it was rewritten or never read ([`Mark::follow`]).
fn read(file: &Path) -> (Arc<Rows>, String) {
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    let mut entry = kept.remove(file).unwrap_or_default();
    let Some((afresh, unended)) = grown(&mut entry.mark, &mut entry.rows, file) else {
        return (Arc::default(), String::new());
    };
    if afresh {
        entry.holding.clear();
    }
    let rows = Arc::clone(&entry.rows);
    kept.insert(file.to_path_buf(), entry);
    (rows, unended)
}

// `rows`, read of `file` to `mark`, brought up to its end: whether they were read again from its start, and the text of its unended last
// line. None for a file with no reading ([`Mark::follow`]).
fn grown(mark: &mut Mark, rows: &mut Arc<Rows>, file: &Path) -> Option<(bool, String)> {
    let mut more = Vec::new();
    let (mut from, mut built) = (rows.len(), Arc::clone(&rows.built));
    let (mut afresh, mut cut) = (false, None);
    let ages = kept_here(file);
    let unended = mark.follow(file, &mut |line| {
        let Some(line) = line else {
            (from, built, afresh) = (0, Arc::default(), true);
            cut = ages.then(|| slim::Cut::of(file)).flatten();
            return;
        };
        let Some((mut v, list)) = object(line) else {
            return;
        };
        if cut.as_mut().is_some_and(|cut| cut.out(&v)) {
            return;
        }
        let row = from + more.len();
        if let Some(list) = list {
            Arc::make_mut(&mut built).add(row, BUILT_ON, &list);
        }
        for (field, list) in slim::lists(&mut v) {
            Arc::make_mut(&mut built).add(row, field, &list);
        }
        more.push(v);
    })?;
    if afresh {
        *rows = Arc::default();
    }
    if !more.is_empty() {
        let was = Arc::unwrap_or_clone(std::mem::take(rows));
        *rows = Arc::new(Rows {
            log: was.log.or_else(|| Some(Arc::default())),
            unended: false,
            values: was.values.with(more),
            built,
        });
    }
    Some((afresh, unended))
}

#[cfg(test)]
mod tests;
