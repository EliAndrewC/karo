// The builder of a red promotion's repair, told for `make promotion-report` as a task's is told here: its steps in order, with the turns and tokens.

use serde_json::{json, Value};

use super::*;

// What the usage log and the transcripts have of one repair.
#[derive(Default)]
pub(crate) struct Repaired {
    pub id: String,
    pub turns: usize,
    pub tokens: i64,
    // Each step: its start and seconds, what it was for, and under it what it was made of, as that report's page has it.
    pub steps: Vec<Value>,
}

// The bullets `lines` of one level, each with those deeper than it, up to the next of its own level, under it.
fn bullets(lines: &[&str]) -> Vec<Value> {
    let deep = |line: &str| line.len() - line.trim_start().len();
    let mut out = Vec::new();
    let mut rest = lines;
    while let Some((line, next)) = rest.split_first() {
        let more = next.iter().take_while(|l| deep(l) > deep(line)).count();
        let (own, after) = next.split_at(more);
        let (said, secs) = whole::taken(line.trim_start().trim_start_matches("* "));
        // its time stands in its own field
        let time = secs.map(told::short_clock).unwrap_or_default();
        let said = said.strip_prefix(time.as_str()).unwrap_or(said);
        out.push(json!({"secs": secs, "name": plain(said.trim_matches([',', ':', ' '])), "under": bullets(own)}));
        rest = after;
    }
    out
}

fn plain(text: &str) -> String {
    whole::shown(text).replace('`', "")
}

fn step(s: &told::Told) -> Value {
    let under: Vec<&str> = s.under.lines().collect();
    json!({"from": s.from, "secs": s.secs, "name": plain(&s.title), "turns": s.turns.unwrap_or(0), "compiles": s.made.compiles, "tests": s.made.tests,
        "under": bullets(&under)})
}

// The repairs `ids` that the usage log under `common` holds whole, none of a repair that no model worked on. The first began at `since`, and all were
// over by `until`.
pub(crate) fn repairs(
    root: &Path,
    common: &Path,
    home: &Path,
    ids: &[String],
    (since, until): (f64, f64),
) -> Vec<Repaired> {
    // PROCESS: `WORK_COMPARED_WITH_DEVELOP.main_name_refused`
    // NAMES MAIN: a promotion, and so its repair, lands there, and the usage log holds the repair under that name
    let main = karo_project::text("{branches.main}").to_owned();
    let done: Vec<(String, String)> = ids.iter().map(|id| (main.clone(), id.clone())).collect();
    // the words are those of the tasks' report, of a repair and of the time that no step covers
    Files::of(root, common);
    if done.is_empty() {
        return Vec::new();
    }
    let got = read(
        &log_of(common, &of_any(&done)),
        &done,
        since - BACK_S,
        &mut |_, _| None,
    );
    let projects = super::super::super::folders::projects(common, &home.join(".claude/projects"));
    let index = Index::between(&projects, &[(since, until)]);
    let found = done
        .iter()
        .flat_map(|(f, id)| index.of(f, std::slice::from_ref(id)));
    let logs = logged(common, since, found.map(|(p, _)| p), &[]);
    let (again, helps) = (Again::default(), names::helps(root));
    let tell = |task: &Task| {
        let w = whole(task, &index, &logs, (&again, &helps), (root, &[]));
        let answers = answers(w.files.iter());
        let mut teller = parts::Teller::of(&w, &answers);
        let mut steps = Vec::new();
        for (n, b) in w.builders.iter().enumerate() {
            teller.next(n + 1 < w.builders.len());
            steps.extend(told::steps(b, &mut teller, &answers).iter().map(step));
        }
        Repaired {
            id: key(task).1.join(","),
            turns: w.turns(),
            tokens: task.sum.tokens,
            steps,
        }
    };
    got.tasks.iter().map(tell).collect()
}
