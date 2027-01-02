// A TASK FILED AS A FILE OF ITS OWN, as every new task is: a feature's by `make task-add F=` (`tasks/F498.T06.md` in its directory), a
// standalone one by `F=standalone`, or by `FORM=file` with no `F=` (`S123`), so that a forgotten `F=` files none. It adds one file and changes no other tracked one. The file is written
// by `karo_records::features::task_file` and read back by it first, so that none is filed malformed.
//
// WHERE EACH THING GOES. The title's leading tags, which [`super::marked`] asks for, become fields: `[kind:
// speed/tooling]` is `kind: speed/tooling`, `[bugfix]` is `bugfix: yes`. `TYPE=`, `WAITS=` (each task by its id, `S118` or `F123.T118`)
// and `FILES=` are `type`, `waits-on` and `touches`; a feature's title may give its waits as a line does, `(waits: T07 lands)`, which goes
// to `waits-on`; the research line is `research`. From the features' new layout on a filing must give its
// type, in `TYPE=` or in the SECTION= file's header ([`typed`]), and the questions of its types go after its text
// ([`super::questions`]), a tooling task's block on the rule it serves after them ([`super::change`]), once one whose words speak of time, memory or tokens has said whether it is there to save them ([`speed_up`]) and a speed-up has named the figure it is to lower ([`super::figure`]), one that names a cost what it will save ([`saving`]), and what needs the step, and until when ([`super::needed`]), and one that comes of the GM's words what they want it for ([`super::purpose`]). What a line's plan section would hold is the text under the header, with `{T}` for the id as a plan section writes it, `T06`: every reader of a section knows its headings by that bare
// id (`plan_text::leading_tasks`), so one opening `F498.T06` would be in no task's section (T34). A SECTION= file may open with a header of
// its own, whose fields are added, `{T}` there the whole id.
//
// ITS END. The id is taken under the feature's filing lock and in its reservations, past those of the lines there still are; `make quick`
// runs over the file; a held pool tree's hand-in takes it, a released tree's is committed and filed onto `staging`, and the coordinator's
// is named in [`super::wrote::Wrote`] for the lane to commit. The tree's lock is held from before the file is written until it is kept or
// gone, so a hand-in meanwhile waits and never takes it half checked ([`super::in_flight`]).
//
// It is told of a task it could fold into, held or put on the run list, and given its place on the priority's list. With no
// `FILES=`, its `touches` are the paths its words name (`touched.rs`).
// PROCESS: TASK_IS_ITS_OWN_FILE.one_file_a_task
// PROCESS: TASK_IS_ITS_OWN_FILE.standalone_task

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_gate_plan::plan::questions::{FIELD, MEASUREMENT};
use karo_gate_plan::plan::rule;
use karo_lane::class_tags::labels::FIELD as LABELS;
use karo_lane_facts::figure::FIELD as FIGURE;
use karo_records::features::lookup::{self, Kind};
use karo_records::features::open_work::RESEARCH;
use karo_records::features::task_turned::{known, tags};
use karo_records::features::{task_file, task_words, tasks, waits, work_type};
use karo_text::py_text::strip;

use super::asks::Asks;
use super::id::{free, next_id, next_standalone, release, reserve};
use super::needed::FIELD as NEEDED;
use super::purpose::FIELD as PURPOSE;
use super::wrote::{Moved, Wrote};
use super::{checked, flags, in_flight, late, lock, marked, saving, speed_up, Put, USAGE};
use crate::tick::{repo_root, Env};
use crate::{raised, reply, Reply};

pub(super) fn refusal(why: &str) -> Reply {
    reply(
        String::new(),
        format!("task-add: refused, nothing written - {why}\n"),
        2,
    )
}

// [`refusal`] of words a step handed over.
pub(super) fn refused(why: String) -> Reply {
    refusal(&why)
}

// A filing that raised, not refused.
pub(super) fn raise_add(why: String) -> Reply {
    raised("task-add", String::new(), "", &why)
}

// What a filing writes, with its words less `--form`: a task's own file, or a note under another task. `Homeless` names neither a feature,
// nor a task to go under, nor `FORM=file`.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Form {
    File(Vec<String>),
    Note(Vec<String>),
    Homeless,
}

// What `words` ask for. Refused for a form there is none of.
pub(super) fn form(words: &[String], env: Env) -> Result<Form, Reply> {
    let Some(at) = words.iter().position(|w| w == "--form") else {
        return Ok(if noted(env) {
            Form::Note(words.to_vec())
        } else if flags(words, "").2.is_empty() {
            Form::Homeless
        } else {
            Form::File(words.to_vec())
        });
    };
    match words.get(at + 1).map(String::as_str) {
        Some("file") => Ok(Form::File([&words[..at], &words[at + 2..]].concat())),
        given => Err(refusal(&format!(
            "FORM={} is no form: every task is filed as a file of its own, so a feature's is asked for by F= alone and a standalone one by FORM=file with no F= (498 T36)",
            given.unwrap_or_default()
        ))),
    }
}

// Whether the filing is a note under another task, `FOLD_INTO=`.
fn noted(env: Env) -> bool {
    env("TASK_FOLD_INTO").is_some_and(|v| !strip(&v).is_empty())
}

// Where the task goes: its feature's number (none for a standalone one), the directory its lock and its reservations are kept under, and
// the one its file is written in.
struct Home {
    number: Option<String>,
    d: PathBuf,
    dir: PathBuf,
}

impl Home {
    // The words that name it on `make task-add`.
    fn again(&self) -> String {
        self.number
            .as_ref()
            .map_or("FORM=file".to_owned(), |n| format!("F={n}"))
    }

    // Its next id: `T07` or `S12`, and as its file writes it, `F498.T07` or `S12`.
    fn next(&self, root: &Path) -> Result<(String, String), String> {
        let Some(number) = &self.number else {
            let id = next_standalone(root, &self.d);
            return Ok((id.clone(), id));
        };
        let own = next_id(&self.d)?;
        let id = format!("F{number}.{own}");
        Ok((own, id))
    }
}

// The standalone tasks' folder.
pub(super) fn folder(root: &Path) -> PathBuf {
    root.join(lookup::home(Kind::Standalone))
}

// Where a filing under `feature`, none for a standalone one, goes; the refusal where it cannot go.
fn home(root: &Path, feature: Option<&String>) -> Result<Home, Reply> {
    if let Some(feature) = feature {
        let d = super::placed(root, feature)?;
        let name = d.file_name().unwrap_or_default().to_string_lossy();
        return Ok(Home {
            number: name.split('-').next().map(str::to_owned),
            dir: d.join(karo_records::features::tasks::DIR),
            d,
        });
    }
    let dir = folder(root);
    Ok(Home {
        number: None,
        d: dir.clone(),
        dir,
    })
}

// A task's file as this filing puts it.
struct OwnFile<'a> {
    home: &'a Home,
    // `T07` or `S12`, as [`Home::next`] gives the two.
    own: String,
    id: String,
    path: PathBuf,
    text: String,
}

impl Put for OwnFile<'_> {
    fn tid(&self) -> &str {
        &self.id
    }

    fn logged(&self) -> String {
        self.id.clone()
    }

    fn take_out(&self) -> Result<(), String> {
        let said = |why: String| format!("{}: {why}", self.path.display());
        let now = std::fs::read_to_string(&self.path).map_err(|e| said(e.to_string()))?;
        if now != self.text {
            return Err(said(format!("something else edited {} while make quick's checks ran, so it is not taken out: remove it by hand", self.id)));
        }
        std::fs::remove_file(&self.path).map_err(|e| said(e.to_string()))?;
        // a folder this file was the first in: gone with it, and one that holds more stays
        for dir in self.path.ancestors().skip(1).take(2) {
            let _ = std::fs::remove_dir(dir);
        }
        Ok(())
    }

    // Makes the file, and fails where one already stands rather than write over it.
    fn put_back(&self) -> Result<(), String> {
        std::fs::create_dir_all(&self.home.dir)
            .and_then(|()| std::fs::File::create_new(&self.path))
            .and_then(|mut f| std::io::Write::write_all(&mut f, self.text.as_bytes()))
            .map_err(|e| format!("{}: {e}", self.path.display()))
    }

    fn release(&self) {
        release(&self.home.d, &self.own);
    }

    fn withdrawn(&self) -> &'static str {
        "its file removed"
    }

    fn again(&self) -> String {
        self.home.again()
    }
}

// What a filing says of its task; `text` goes under the file's header and may open with a header of its own.
struct Said<'a> {
    title: String,
    description: String,
    // as they open the file's text
    details: String,
    tags: Vec<(String, String)>,
    // what it waits on by its title, and touches by its procedure, each before what the command gives
    waits_on: String,
    touches: String,
    // its `type`, "" where the text's own header gives it, or none is owed
    work: String,
    // the warnings of its tags likely misspelled
    warned: String,
    // its `research` field and the boxes it is filed with
    research: super::research::Filed,
    text: String,
    section: &'a str,
}

// The task's file under its ids `(own, id)`, as [`Home::next`] gives the two, and the warnings of fields likely misspelled; or
// why it would be malformed.
fn composed(said: &Said, (own, id): (&str, &str), env: Env) -> Result<(String, String), String> {
    let [header, text] = [id, own].map(|t| said.text.replace("{T}", t));
    let (drafted, under) = if text.lines().next().map(str::trim_end) == Some(task_file::FENCE) {
        let of = |text| task_file::split(text).map_err(|faults| faults.join("; "));
        (of(&header)?.0, of(&text)?.1)
    } else {
        (Vec::new(), text.as_str())
    };
    let files = env("TASK_FILES").unwrap_or_default();
    let given = [
        format!("{} {}", said.waits_on, super::needs::waited(env)),
        format!("{} {}", said.touches, super::one_line(&files)),
    ];
    let mut fields = vec![
        ("id", id),
        ("title", &said.title),
        // the text's own header may give it
        (
            task_file::DESCRIPTION,
            if drafted.iter().any(|(k, _)| *k == task_file::DESCRIPTION) {
                ""
            } else {
                &said.description
            },
        ),
        (task_file::TYPE, &said.work),
        ("waits-on", strip(&given[0])),
        ("touches", strip(&given[1])),
    ];
    fields.extend(said.tags.iter().map(|(k, v)| (k.as_str(), v.as_str())));
    if !said.research.field.is_empty() && !drafted.iter().any(|(k, _)| *k == RESEARCH) {
        fields.push((RESEARCH, &said.research.field));
    }
    fields.extend(&drafted);
    let mut warned = said.warned.clone();
    let ours = |key: &str| [rule::FIELD, rule::CONFIRMED, FIGURE, NEEDED, PURPOSE].contains(&key);
    for (key, _) in drafted.iter().filter(|(key, _)| !ours(key)) {
        if let Some(like) = task_file::misspelled(key, &known()) {
            let _ = writeln!(warned, "task-add: no tool reads the field `{key}` of SECTION={}: `{like}` misspelled? Filed as written, and ignored", said.section);
        }
    }
    let whole = task_file::written(
        &fields,
        &format!(
            "{}{}{}",
            said.research.boxes,
            said.details,
            under.trim_start_matches('\n')
        ),
    );
    match task_file::read(id, &whole) {
        Ok(_) => Ok((whole, warned)),
        Err(faults) => Err(faults.join("; ")),
    }
}

// `types` as a filing may give them: with a place for what the work is on where they do not say it.
fn with_subject(types: &str) -> String {
    let place = super::subject::asked(types).map_or(", <what the work is on>", |()| "");
    format!("{types}{place}")
}

// PROCESS: TASK_IS_ITS_OWN_FILE.type_owed
// The `type` that the filing in `home` writes, and the task's types: `line` is the task's as a line with its FILES=, `text` what goes under
// its header. It writes `TYPE=` as it is given where the layout owes none; else the types as the list has them, "" where `text`'s own header
// gives them. A filing that gives none is refused with what the signs of its line suggest, and the sorts of work their question lists go by.
fn typed(home: &Home, (line, text): (&str, &str), env: Env) -> Result<(String, String), Reply> {
    let given = env("TASK_TYPE").unwrap_or_default();
    let given = super::one_line(&given);
    let given = strip(&given);
    let (root, rel) = lookup::place_of(&home.d);
    if !work_type::owed_at(&rel) {
        return Ok((given.to_owned(), given.to_owned()));
    }
    // a header that does not read is refused where the file is composed
    let header = task_file::split(text).map_or(Vec::new(), |(fields, _)| fields);
    let own = header
        .iter()
        .find(|(k, v)| *k == task_file::TYPE && !v.is_empty());
    let signs = work_type::of(line);
    // the sorts are told with the type, and which types do not stand alone; every list's page is read for them, so a refusal alone asks
    let sorts = || {
        let table = super::questions::table(&root, None);
        format!("{}{table}", super::subject::BESIDE)
    };
    let named = |types: &str| {
        work_type::named(types).map_err(|why| refusal(&format!("TYPE=: {why}{}", sorts())))
    };
    if let Some((_, own)) = own.filter(|_| given.is_empty()) {
        return named(own).map(|types| (String::new(), types));
    }
    if !given.is_empty() {
        return named(given).map(|types| (types.clone(), types));
    }
    let like = if signs.is_empty() {
        String::new()
    } else {
        format!("; its line shows TYPE=\"{}\"", with_subject(&signs))
    };
    Err(refusal(&format!(
        "a task's file says what its work is on (498 FR-002): give TYPE=, {}{like}{}",
        work_type::all(),
        sorts()
    )))
}

// Refuses a note under another task, which is no task to file.
fn no_note(env: Env) -> Result<(), Reply> {
    if noted(env) {
        return Err(refusal("FOLD_INTO= writes a note under another task, and FORM=file files a task of its own: give one"));
    }
    Ok(())
}

// `title` without its `(waits: T07 lands)`, and the tasks that names by their ids across features, "" where it waits on no landing.
// Refused for a standalone task, which has no feature for a bare `T07` to be of, and where the clause names no task of the feature.
fn waiting(title: String, home: &Home) -> Result<(String, String), Reply> {
    let Some((left, named)) = waits::cut(&title) else {
        return Ok((title, String::new()));
    };
    let on: Vec<String> = home.number.as_ref().map_or_else(Vec::new, |number| {
        let all = tasks::all_text(&home.d).unwrap_or_default();
        let ids = all.lines().filter_map(tasks::line_id);
        ids.filter(|id| named(id))
            .map(|id| format!("F{number}.{id}"))
            .collect()
    });
    if on.is_empty() {
        return Err(refusal("the title's (waits: ...) names no task of the feature it is filed in: take it out and give WAITS=\"F498.T07 S118\", each task by its id"));
    }
    Ok((left, on.join(" ")))
}

// What the asks of a task's types answered.
struct Types {
    // the `type` written, and the task's types, as [`typed`] gives the two
    work: String,
    types: String,
    // to [`speed_up::SPEED_UP`] and [`speed_up::TOKENS`]
    said: [speed_up::Answer; 2],
    asked: super::questions::Asked,
}

// The asks that go by the types of the task `line`, `title` its title without the tags, `shows` its line with its FILES=, `text` what goes
// under its header. Where the type is not given, the types its line shows stand in, and `<type>` where it shows none, so that a line that
// speaks of time or of tokens is still asked about it.
fn types_of(
    asks: &mut Asks,
    home: &Home,
    (root, performance): (&Path, bool),
    (line, title, shows, text): (&str, &str, &str, &str),
) -> Types {
    let env = asks.env();
    let typed = typed(home, (shows, text), env);
    let known = typed.is_ok();
    let (work, types) = asks.or(typed, &["TYPE", "SORT"], || {
        let signs = work_type::of(shows);
        let none = signs.is_empty();
        let types = if none { "<type>".to_owned() } else { signs };
        (String::new(), types)
    });
    if !known && asks.lacks("TYPE") && super::subject::asked(&types).is_err() {
        asks.part("TYPE", format!("<what the work is on, and {types}>"));
    }
    let said = [&speed_up::SPEED_UP, &speed_up::TOKENS].map(|ask| {
        let said = speed_up::asked(ask, (line, title), &types, env);
        let said = said.map_err(|why| refusal(&why));
        asks.or(said, &[ask.field, "FIGURE", "NEEDED"], || {
            speed_up::Answer::NotAsked
        })
    });
    let mut asked = super::questions::Asked::default();
    // a refused type has told of its sorts, and of no subject
    if known {
        asked = sorted(asks, root, (&types, text), performance);
    }
    Types {
        work,
        types,
        said,
        asked,
    }
}

// The questions of the task's `types`, given, `text` what goes under its header. Refused where they do not say what the work is on, or a sort
// is wanting: the line then keeps what was given of the two and has a place for each part that was not.
fn sorted(
    asks: &mut Asks,
    root: &Path,
    (types, text): (&str, &str),
    performance: bool,
) -> super::questions::Asked {
    use super::{questions, subject};
    let env = asks.env();
    let sorts = questions::asked(root, (types, text), (env, performance));
    let mut place = sorts.as_ref().err().and_then(|r| r.sorts.clone());
    if let Err(why) = subject::asked(types) {
        let table = questions::table(root, Some(&subject::SUBJECTS));
        asks.or(Err(refusal(&format!("{why}{table}"))), &[], || ());
        asks.part("TYPE", with_subject(types));
        let own = place.or_else(|| env("TASK_SORT"));
        let own = own.filter(|own| !strip(own).is_empty()).into_iter();
        let next = format!("<its type>: {}", questions::PLACE);
        let sorts: Vec<String> = own.chain([next]).collect();
        place = Some(sorts.join(", "));
    }
    if let Some(place) = place {
        asks.part("SORT", place);
    }
    asks.or(
        sorts.map_err(|r| refusal(&r.why)),
        &[],
        questions::Asked::default,
    )
}

// Where the filing goes, and whether that is where it asked to: a home not given or not there is refused, and the standalone tasks'
// stands in.
fn home_of(asks: &mut Asks, root: &Path, feature: Option<&String>) -> Result<(Home, bool), Reply> {
    match home(root, feature) {
        Ok(home) => Ok((home, !asks.is_homeless())),
        Err(refused) => {
            asks.or(Err(refused), &[], || ());
            Ok((home(root, None)?, false))
        }
    }
}

// The title of `line` without its wait, and what it waits on ([`waiting`]). Where the home is a stand-in (`housed` false) the wait is not
// read: its `T07` is of a feature not known.
fn waits_of(asks: &mut Asks, line: &str, (home, housed): (&Home, bool)) -> (String, String) {
    let as_is = || (line.to_owned(), String::new());
    if housed {
        asks.or(waiting(line.to_owned(), home), &[], as_is)
    } else {
        as_is()
    }
}

// What the title, the description and the SECTION= file of a filing say.
struct Worded {
    title: String,
    // with the clause of its wait at its end
    description: String,
    tags: Vec<(String, String)>,
    // the title and the description as one line, without the tags
    words: String,
    // the warnings of its tags likely misspelled
    warned: String,
    // what it waits on by its title, and by that and its procedure
    waits_on: String,
    on: String,
    // the SECTION= file, "" where none is given
    given: String,
}

// The asks of the task `line` itself: a title and a description that hold, and what it needs to wait on.
fn worded(
    asks: &mut Asks,
    (root, home, housed): (&Path, &Home, bool),
    (line, details): (&str, &str),
    section_path: &Path,
) -> Worded {
    let env = asks.env();
    let (title, waits_on) = waits_of(asks, line, (home, housed));
    let (tags, words, warned) = tags(&title);
    let (title, description) = task_words::parted(&words);
    let (title, clause) = super::waits::apart(title);
    let owed: &[&str] = if description.is_empty() {
        &["DESCRIPTION"]
    } else {
        &[]
    };
    asks.or(super::parts::held(&title, description), owed, || ());
    let description = format!("{description} {clause}").trim().to_owned();
    // one that does not read is refused where the text is written
    let given = std::fs::read_to_string(section_path).unwrap_or_default();
    // PROCESS: `POOL_TREES_KEPT_BUSY.need_held_at_filing`
    let on = format!("{waits_on} {}", lookup::waited_on(&given).join(" "));
    let said = format!("{title}. {description}\n{details}");
    let need = super::needs::asked(root, &said, (&on, home.number.as_deref()), env);
    let need = need.map_err(|why| {
        super::record("refused", &title, "needs:asked");
        refusal(&why)
    });
    asks.or(need, &["WAITS"], || ());
    Worded {
        title,
        description,
        tags,
        words,
        warned,
        waits_on,
        on,
        given,
    }
}

// PROCESS: BUILDER_SCHEDULING_POLICY.perf_by_benefit
// What a speed-up, or a filing that names a cost, says it will save; "" where nothing is asked.
fn saved_by(
    asks: &mut Asks,
    (root, performance): (&Path, bool),
    (line, asked_of): (&str, &str),
    (worded, types): (&Worded, &str),
) -> String {
    let given = &worded.given;
    let own = task_file::split(given).map_or(Vec::new(), |(fields, _)| fields);
    let perf = performance || karo_queue::builder_queue::perf::performance("", line, "");
    let has = perf
        || worded.tags.iter().any(|(k, _)| k == saving::FIELD)
        || own.iter().any(|(k, _)| *k == saving::FIELD);
    let whole = format!("{line} {asked_of} {given}");
    saving::asked(root, (&worded.title, &whole), (types, has), asks)
}

// What each ask that the text's own header may answer got: the value its field is written with, "" where none is owed.
struct Fields {
    research: super::research::Filed,
    rule: String,
    figure: String,
    needed: String,
    purpose: String,
}

// The value of `key` in the header that `text` opens with; one that does not read is refused where the file is composed.
fn drafted<'t>(text: &'t str, key: &str) -> Option<&'t str> {
    let header = task_file::split(text).map_or(Vec::new(), |(fields, _)| fields);
    header.into_iter().find(|(k, _)| *k == key).map(|(_, v)| v)
}

// The asks of [`Fields`], for the task `line` of these `types`, `words` its title and description, `asked_of` its details.
fn fields_of(
    asks: &mut Asks,
    (root, physical): (&Path, bool),
    (line, words, types): (&str, &str, &str),
    (text, asked_of): (&str, &str),
) -> Fields {
    let env = asks.env();
    let own = drafted(text, RESEARCH).is_some();
    let research = super::researched(root, (own, physical), asks);
    karo_os::steps::at("task-add:rule");
    let rule = super::rule::asked(root, line, drafted(text, rule::FIELD), env);
    let rule = asks.or(rule.map_err(|why| refusal(&why)), &["RULE"], String::new);
    let figure = super::figure::asked(root, types, drafted(text, FIGURE), env);
    let figure = figure.map_err(|why| refusal(&why));
    let figure = asks.or(figure, &["FIGURE"], String::new);
    let needed = super::needed::asked(types, drafted(text, NEEDED), env);
    let needed = needed.map_err(|why| refusal(&why));
    let needed = asks.or(needed, &["NEEDED"], String::new);
    let whole = format!("{text}\n{asked_of}");
    let purpose = super::purpose::asked((words, &whole), drafted(text, PURPOSE), env);
    let purpose = purpose.map_err(|why| refusal(&why));
    let purpose = asks.or(purpose, &["PURPOSE"], String::new);
    Fields {
        research,
        rule,
        figure,
        needed,
        purpose,
    }
}

// PROCESS: FEATURE_TASK_CAP.late_task_split_out
// Where the filing goes once a late task of a feature is made a standalone one: its home, the line its text opens with, and what its
// filer is told.
fn split_out(
    root: &Path,
    (home, housed): (Home, bool),
    (worded, types, research): (&Worded, &str, &str),
    env: Env,
) -> Result<(Home, String, String), Reply> {
    let waits = format!("{} {}", worded.on, super::needs::waited(env));
    let number = home.number.as_deref().filter(|_| housed);
    let split = late::split(
        root,
        number.map(|n| (n, home.d.as_path())),
        late::Filed {
            words: (&worded.title, &worded.description),
            types,
            waits: &waits,
            fields: &worded.tags,
            research,
        },
    );
    Ok(match split {
        Some((moved, told)) => (self::home(root, None)?, moved, told),
        None => (home, String::new(), String::new()),
    })
}

// The text's last asks, its blocks and the fields of `worded` that `fields` and `saved` fill, the refusals of every ask told here.
fn text_of(
    asks: &mut Asks,
    (root, home, line): (&Path, &Home, &str),
    text: &mut String,
    (fields, saved, types): (&Fields, String, &Types),
    tags: &mut Vec<(String, String)>,
) -> Result<(), Reply> {
    let env = asks.env();
    // PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.shape_asked_once_a_phase
    let feature = home.number.as_ref().map(|_| home.d.as_path());
    let shape = super::shape::asked(root, feature, env).map_err(refused);
    let shape = asks.or(shape, &["SHAPE"], Default::default);
    let labeled = super::label::asked(root, line, drafted(text, LABELS), env);
    let labeled = labeled.map_err(|why| refusal(&why));
    let labeled = asks.or(labeled, &["LABELS"], String::new);
    let change = super::change::block(root, line, text).map_err(refused)?;
    asks.end()?;
    *text += &types.asked.blocks;
    *text += &shape.block;
    *text += &change;
    let lists = [types.asked.lists.as_str(), shape.list];
    let lists: Vec<&str> = lists.into_iter().filter(|l| !l.is_empty()).collect();
    let filled = |(_, v): &(&str, String)| !v.is_empty();
    let own = [
        (FIELD, lists.join(", ")),
        (super::shape::FIELD, shape.field),
        (rule::FIELD, fields.rule.clone()),
        (FIGURE, fields.figure.clone()),
        (NEEDED, fields.needed.clone()),
        (LABELS, labeled),
        (saving::FIELD, saved),
    ];
    let own = own.into_iter().filter(filled);
    tags.extend(own.map(|(k, v)| (k.to_owned(), v)));
    // ahead of the rest: a builder reads the head of the file
    if !fields.purpose.is_empty() {
        tags.insert(0, (PURPOSE.to_owned(), fields.purpose.clone()));
    }
    Ok(())
}

// The filing of a task's own file, with the `words` left of the command line and `title` on one line.
pub(super) fn cli(
    words: &[String],
    cwd: &Path,
    title: &str,
    asks: &mut Asks,
    wrote: &mut Wrote,
) -> Result<Reply, Reply> {
    let env = asks.env();
    let (physical, performance, args, section, tagged) = flags(words, title);
    if args.len() > 1 || tagged.is_empty() {
        return Err(reply(String::new(), USAGE.to_owned(), 2));
    }
    karo_os::steps::at("task-add:asks");
    let root = repo_root(cwd);
    asks.or(no_note(env), &[], || ());
    // the line it would have been, by which a hint and a list read it
    let (line, wrapped) = marked(&tagged, &root, performance, asks);
    let details = super::parts::details(env);
    // the GM's words may stand in the details alone
    let asked_of = super::parts::flat(&details);
    let place = super::placing(&format!("{line} {asked_of}"), asks);
    asks.or(super::no_task(&root, &line, env), &[], || ());
    // the standalone tasks' home named as a feature is (`F=standalone`, a brief's own word for it) files a standalone task
    let feature = args.first().filter(|f| !lookup::is_home(f));
    let (home, housed) = home_of(asks, &root, feature)?;
    let (section, section_path) = asks.section(cwd, section);
    let quick = asks.or(super::quick_of(&root, env), &[], Default::default);
    let said = (line.as_str(), details.as_str());
    let worded = worded(asks, (&root, &home, housed), said, &section_path);
    let files = env("TASK_FILES").unwrap_or_default();
    let shows = format!("{line} {}", super::one_line(&files));
    let of = (line.as_str(), worded.title.as_str(), shows.as_str());
    let types = types_of(
        asks,
        &home,
        (&root, performance),
        (of.0, of.1, of.2, &worded.given),
    );
    let saved = saved_by(
        asks,
        (&root, performance),
        (&line, &asked_of),
        (&worded, &types.types),
    );
    // by the types and not the lists attached, so that a filing refused for its sort is not asked for the checklist beside it
    let mut each = types.types.split(',');
    let measured = each.any(|t| t.trim().eq_ignore_ascii_case(MEASUREMENT));
    // the root, not the folder, which may not stand yet: both answer for the clone's review tier
    karo_os::steps::at("task-add:lists");
    let list = super::listed(&root, &line, &section_path, measured, asks);
    let base = super::base_text(&line, &section, &section_path);
    let text = base.map_err(|why| raised("task-add", String::new(), "", &why))? + &list;
    let asked = Answered {
        root: &root,
        line: &line,
        shows: &shows,
        // all that names a file or quotes the GM
        whole: format!("{line} {asked_of}"),
        asked_of: &asked_of,
        details: &details,
        section: &section,
        physical,
        worded,
        types,
        saved,
        text,
    };
    let (home, filing) = settled(asks, (home, housed), asked)?;
    karo_os::steps::at("task-add:lock");
    let _filing = lock(&root, &home.d, env)?;
    let (own, mut done) = put(&root, (&home, &filing), quick, asks, wrote)?;
    done.stderr.insert_str(0, &wrapped);
    karo_os::steps::at("task-add:holds");
    let done = super::fold::told(&root, &home.d, &own, &filing.whole, env, done);
    let done = super::paused(&root, &home.d, &own, done, env);
    let at = (root.as_path(), home.d.as_path());
    Ok(super::priority::put(at, (&own, &line), &place, done))
}

// What a filing's first asks answered, its text not yet whole.
struct Answered<'a> {
    root: &'a Path,
    line: &'a str,
    // the line with its FILES=, and with its details
    shows: &'a str,
    whole: String,
    asked_of: &'a str,
    details: &'a str,
    section: &'a str,
    physical: bool,
    worded: Worded,
    types: Types,
    saved: String,
    text: String,
}

// A filing with every ask answered: the task, and what its filer is told beside the command's own words.
struct Filing<'a> {
    said: Said<'a>,
    whole: String,
    // that it was made a standalone task, its further question lists, and the paths read out of its words
    told: String,
    also: String,
    read: String,
    answers: [speed_up::Answer; 2],
}

// The asks that are left once the text is there, and the filing they make, with the home it goes to.
fn settled<'a>(
    asks: &mut Asks,
    home: (Home, bool),
    asked: Answered<'a>,
) -> Result<(Home, Filing<'a>), Reply> {
    let env = asks.env();
    let Answered {
        root,
        line,
        shows,
        whole,
        asked_of,
        details,
        section,
        physical,
        mut worded,
        types,
        saved,
        mut text,
    } = asked;
    let of = (line, worded.words.as_str(), types.types.as_str());
    let fields = fields_of(asks, (root, physical), of, (&text, asked_of));
    let of = (
        &worded,
        types.types.as_str(),
        fields.research.field.as_str(),
    );
    let (home, moved, told) = split_out(root, home, of, env)?;
    let at = (root, &home, line);
    let of = (&fields, saved, &types);
    text_of(asks, at, &mut text, of, &mut worded.tags)?;
    // a filer who has said that it is no speed-up, or saves no tokens, is not told that it looks like one
    let mut settled = types.types.clone();
    for (ask, said) in [&speed_up::SPEED_UP, &speed_up::TOKENS]
        .iter()
        .zip(types.said)
    {
        if said.is_no() {
            settled = format!("{settled}, {}", ask.of);
        }
    }
    let (touches, read) = super::touched::asked(root, (line, &worded.given), env);
    let also = super::questions::also(root, shows, &settled, &text);
    let said = Said {
        title: worded.title,
        description: worded.description,
        details: moved + &super::parts::opening(details),
        tags: worded.tags,
        waits_on: worded.waits_on,
        touches,
        work: types.work,
        warned: worded.warned,
        research: fields.research,
        text,
        section,
    };
    let filing = Filing {
        said,
        whole,
        told,
        also,
        read,
        answers: types.said,
    };
    Ok((home, filing))
}

// The filing written under the tree's lock, its own held by the caller, as [`filed`] does, and what its filer is told of it.
fn put(
    root: &Path,
    (home, filing): (&Home, &Filing),
    quick: (String, Vec<String>),
    asks: &Asks,
    wrote: &mut Wrote,
) -> Result<(String, Reply), Reply> {
    karo_os::steps::at("task-add:id");
    let tree = in_flight::hold(root).map_err(raise_add)?;
    let (own, mut done) = filed(root, (home, &filing.said), quick, asks, wrote)?;
    drop(tree);
    if done.code == 0 {
        done.stdout += &filing.told.replace("{S}", &own);
        done.stderr.insert_str(0, &filing.also);
        done.stderr += &filing.read;
        done.stderr += &super::wide::told(&filing.whole);
        if home.number.is_some() {
            let held = super::id::count(&home.d).unwrap_or_default();
            done.stderr += &super::shape::told(&home.d, held);
        }
        for (ask, answer) in [&speed_up::SPEED_UP, &speed_up::TOKENS]
            .iter()
            .zip(filing.answers)
        {
            answer.counted(ask, &filing.said.title);
        }
    }
    Ok((own, done))
}

// The file written and taken to its end, under the filing's lock and the tree's; its id in its feature, and what was said.
fn filed(
    root: &Path,
    (home, said): (&Home, &Said),
    (quick_ok, lines): (String, Vec<String>),
    asks: &Asks,
    wrote: &mut Wrote,
) -> Result<(String, Reply), Reply> {
    let env = asks.env();
    let raise = |why: String| raised("task-add", String::new(), "", &why);
    // the feature as a refusal's `make task-add F=<it>` names it
    let on_command = home
        .number
        .clone()
        .unwrap_or_else(|| " FORM=file".to_owned());
    let released = super::tree_of(root, &on_command, &said.title)?;
    super::twice::twice(root, &said.title, env).map_or(Ok(()), Err)?;
    // a closed feature alone is refused, however many tasks an open one holds
    // PROCESS: FEATURE_TASK_CAP.task_cap
    if let Some(refused) = home
        .number
        .as_ref()
        .and_then(|_| super::closed::refusal(&home.d))
    {
        return Err(super::closed::or_standalone(
            refused,
            &asks.standalone(&said.waits_on),
        ));
    }
    let (own, id) = home.next(root).map_err(raise)?;
    free(root, &id).map_err(refused)?;
    let (text, mut warned) = composed(said, (&own, &id), env)
        .map_err(|why| refusal(&format!("the task's file would be malformed: {why}")))?;
    // a wait on nothing would hold the task for ever (S3306)
    let waits = karo_records::features::lookup::waited_on(&text);
    let dead: Vec<String> = waits
        .iter()
        .filter(|w| karo_records::features::lookup::nowhere(root, w))
        .cloned()
        .collect();
    if !dead.is_empty() {
        return Err(refusal(&format!(
            "WAITS= names {}, which no task file of this repository holds, open or closed: the task could never start - name a task or feature filed here (another project's queue cannot be waited on)",
            dead.join(", ")
        )));
    }
    // a task may name this one before it is filed (S2747)
    // PROCESS: `POOL_TREES_KEPT_BUSY.unread_wait_refused`
    if let Some(way) = karo_records::features::lookup::round_filed(root, &id, &waits) {
        return Err(refusal(&format!(
            "WAITS=: {way}: none of them could start - leave out the wait here, or take the other out of its task's waits-on first"
        )));
    }
    if !said.section.is_empty() && super::lacks_red_exit(&said.text) {
        warned.push_str(&super::red_exit_note(said.section));
    }
    reserve(&home.d, &own).map_err(raise)?;
    let put = OwnFile {
        path: home.dir.join(format!("{id}.md")),
        home,
        own,
        id,
        text,
    };
    let rel = put.path.strip_prefix(root).unwrap_or(&put.path);
    // the id its feature knows it by, as a line's filing says it: the carry's record, the close-out's script and a builder's report take it
    let out = format!("task-add: {} filed in {}\n", put.own, rel.display());
    karo_os::steps::at("task-add:checks");
    let done = checked(root, &put, &lines, (out, warned), &quick_ok).map_err(raise)?;
    if done.code != 0 {
        return Err(done);
    }
    wrote.moved.push(Moved {
        path: put.path.clone(),
        before: None,
        after: Some(put.text.clone()),
    });
    karo_os::steps::at("task-add:commit");
    let done = match released {
        Some(r) => {
            let paths = [rel.to_string_lossy().into_owned()];
            super::released::commit(root, &r, (&put.id, &paths), done, env)
        }
        None => done,
    };
    Ok((put.own, done))
}
