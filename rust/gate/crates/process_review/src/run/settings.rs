// The settings of the run, `.settings/process-review.json`: every limit of it, and the reports with the checklist and the steps of each.

use std::path::Path;

use serde_json::Value;

pub const FILE: &str = ".settings/process-review.json";

pub struct Settings(Value);

// One report: its name, how the names of the steps it holds begin ("" for all that no other holds), its checklist, the make commands that
// print it, those run before them for what they bring up to date, the words by which it says that nothing ran, whether its text numbers lines of its own to be answered, and whether what its questions find goes
// before all else, as does a report that comes round only once in a long while, or one whose findings lose no time and would stand behind every slow step.
pub struct Report {
    pub name: String,
    pub holds: String,
    pub checklist: String,
    pub before: Vec<String>,
    pub commands: Vec<String>,
    pub nothing: String,
    pub lines: bool,
    pub first: bool,
}

impl Settings {
    // # Errors
    // The file could not be read, or is no JSON.
    pub fn read(tree: &Path) -> Result<Self, String> {
        let at = karo_text::settings_dir::at(tree, FILE);
        let text = std::fs::read_to_string(&at).map_err(|e| format!("{}: {e}", at.display()))?;
        let read = serde_json::from_str(&text);
        read.map(Self).map_err(|e| format!("{FILE}: {e}"))
    }

    // The settings under `name`, by themselves.
    #[must_use]
    pub fn part(&self, name: &str) -> Self {
        Self(self.0[name].clone())
    }

    #[must_use]
    pub fn on(&self) -> bool {
        self.0["on"] == true
    }

    #[must_use]
    pub fn number(&self, name: &str) -> f64 {
        self.0[name].as_f64().unwrap_or_default()
    }

    #[must_use]
    pub fn count(&self, name: &str) -> usize {
        let n = self.0[name].as_u64().unwrap_or_default();
        usize::try_from(n).unwrap_or_default()
    }

    #[must_use]
    pub fn text(&self, name: &str) -> &str {
        self.0[name].as_str().unwrap_or_default()
    }

    // The tokens one agent of the type `agent` may use; none for one that only its time bounds.
    #[must_use]
    pub fn share(&self, agent: &str) -> Option<u64> {
        self.0["shares"][agent].as_u64()
    }

    // The pairs of words listed under `name`.
    #[must_use]
    pub fn pairs(&self, name: &str) -> Vec<(String, String)> {
        let rows = self.0[name].as_array().into_iter().flatten();
        let pair = |r: &Value| Some((r[0].as_str()?.to_owned(), r[1].as_str()?.to_owned()));
        rows.filter_map(pair).collect()
    }

    #[must_use]
    pub fn reports(&self) -> Vec<Report> {
        let rows = self.0["reports"].as_array().into_iter().flatten();
        rows.map(|r| {
            let text = |k: &str| r[k].as_str().unwrap_or_default().to_owned();
            let listed = |k: &str| {
                let rows = r[k].as_array().into_iter().flatten();
                let words = rows.filter_map(|c| c.as_str().map(str::to_owned));
                words.collect::<Vec<String>>()
            };
            Report {
                name: text("name"),
                holds: text("holds"),
                checklist: text("checklist"),
                before: listed("before"),
                commands: listed("commands"),
                nothing: text("nothing"),
                lines: r["lines"] == true,
                first: r["first"] == true,
            }
        })
        .collect()
    }
}
