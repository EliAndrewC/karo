// The builder of a red promotion's repair, told for `make promotion-report` as a task's is told here: its steps in order, with the turns and tokens.

use serde_json::{json, Value};

use super::story::Stretch;
use super::*;

// What the usage log and the transcripts have of one repair.
pub(crate) struct Repaired {
    pub id: String,
    pub turns: usize,
    pub tokens: i64,
    // Each step: its span, what it was for, and what it was made of.
    pub steps: Vec<Value>,
}

fn step(s: &Stretch, title: &str) -> Value {
    let rows = |rows: &story::Rows| -> Vec<Value> {
        let mut each: Vec<(&String, &f64)> = rows.iter().filter(|r| *r.1 > REST).collect();
        each.sort_by(|a, b| b.1.total_cmp(a.1));
        let said = |row: &str| whole::shown(&s.shown(row)).replace('`', "");
        let each = each.into_iter();
        each.map(|(row, secs)| json!({"name": said(row), "secs": secs}))
            .collect()
    };
    json!({"from": s.span.0, "secs": s.secs(), "name": whole::shown(title).replace('`', ""), "turns": s.turns,
        "compiles": s.made.compiles, "tests": s.made.tests, "rows": rows(&s.rows), "beside": rows(&s.beside)})
}

// The repairs `ids` that the usage log under `common` holds whole, none of a repair that no model worked on. `since` is the start of the first.
pub(crate) fn repairs(
    root: &Path,
    common: &Path,
    home: &Path,
    ids: &[String],
    since: f64,
) -> Vec<Repaired> {
    let main = karo_project::text("{branches.main}").to_owned();
    let done: Vec<(String, String)> = ids.iter().map(|id| (main.clone(), id.clone())).collect();
    if done.is_empty() {
        return Vec::new();
    }
    // its words are those of the tasks' report
    Files::of(root, common);
    let got = read(&log(common), &done, since - BACK_S, &mut |_, _| None);
    let projects = super::super::super::folders::projects(common, &home.join(".claude/projects"));
    let index = Index::new(&projects, since - BACK_S);
    let found = done
        .iter()
        .flat_map(|(f, id)| index.of(f, std::slice::from_ref(id)));
    let sids: BTreeSet<String> = found
        .map(|(p, _)| super::super::super::read::session(p))
        .collect();
    let logs = logged(common, since - BACK_S, &sids);
    let (again, helps) = (Again::default(), names::helps(root));
    let tell = |task: &Task| {
        let w = whole(task, &index, &logs, (&again, &helps), (root, &[]));
        let answers = answers(w.files.iter());
        let mut teller = parts::Teller::of(&w, &answers);
        let mut steps = Vec::new();
        for (n, b) in w.builders.iter().enumerate() {
            teller.next(n + 1 < w.builders.len());
            for s in &b.told {
                steps.push(step(s, &told::heading(s, &teller.steps(s))));
            }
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
