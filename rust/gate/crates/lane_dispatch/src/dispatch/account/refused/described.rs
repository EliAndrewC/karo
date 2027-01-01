// A builder on a described key, with no real key and no real `claude`: its launch, its command, its transcript and the secrets file.

use std::path::{Path, PathBuf};

use karo_lane::tiers::{set, By, BUILDER_ACCOUNT};
use serde_json::{json, Value};

use crate::dispatch::{account, alone, prompt_of, stand};

// The session's id.
pub const SESSION: &str = "5e55";

const KEYS: &str = "KARO_KEY_ELI=sk-e\nKARO_WORKSPACE_ELI=w\nKARO_BUDGET_ELI=200\nKARO_KEY_JULIE=sk-j\nKARO_WORKSPACE_JULIE=w\nKARO_BUDGET_JULIE=200\n";

// The environment whose home is `home`.
pub fn env(home: &Path) -> impl Fn(&str) -> Option<String> {
    let home = home.to_string_lossy().into_owned();
    move |k: &str| (k == "HOME").then(|| home.clone())
}

// The clone whose home is `home` set to start builders on `eli`, both keys on file.
pub fn keys(home: &Path) {
    let by = By {
        why: "a described key",
        who: "test",
        utc: "2026-12-20T12:00:00Z",
    };
    set(home, BUILDER_ACCOUNT, "eli", by).unwrap();
    let file = account::path(&env(home)).unwrap();
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, KEYS).unwrap();
}

// A builder launched now on `eli` into `tree` with marker `mark`, its program a stand-in that prints its words and its prompt and ends:
// its output file.
pub fn launched(common: &Path, home: &Path, (tree, mark): (&Path, &str)) -> String {
    let stub = home.join("stub-claude");
    stand::script(&stub, "#!/bin/sh\necho \"$@\"\ncat\n");
    let agents = karo_lane_facts::launched::path(common);
    let dir = agents.parent().unwrap();
    std::fs::create_dir_all(dir).unwrap();
    std::fs::create_dir_all(tree).unwrap();
    let out = dir.join(format!("{mark}-first.log"));
    std::fs::write(&out, "Credit balance is too low\n").unwrap();
    std::fs::write(prompt_of(&out), "the first prompt\n").unwrap();
    let cmd = json!([stub.to_string_lossy(), "-p"]);
    std::fs::write(alone::cmd_of(&out), cmd.to_string()).unwrap();
    let now = karo_gate_core::record::repo::utc_now();
    let line = json!({"utc": now, "tree": tree.to_string_lossy(), "pid": 4242, "marker": mark, "agent_log": out.to_string_lossy(), "account": "eli"});
    std::fs::write(agents, format!("{line}\n")).unwrap();
    out.to_string_lossy().into_owned()
}

// The transcript of `tree`'s session under `home`.
pub fn transcript(home: &Path, tree: &Path) -> PathBuf {
    let name = tree.to_string_lossy().replace(['/', '.'], "-");
    let dir = home.join(".claude/projects").join(name);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(format!("{SESSION}.jsonl"))
}

// The session of `tree` whose last turn, now, is the API error `error` saying `text`, as Claude Code writes one.
pub fn refused(home: &Path, tree: &Path, error: &str, text: &str) {
    // a real line has parts of a second too, which tell two refusals of one second apart
    let part = std::time::UNIX_EPOCH.elapsed().unwrap().subsec_nanos();
    let now = karo_gate_core::record::repo::utc_now().replace('Z', &format!(".{part:09}Z"));
    let line: Value = json!({"type": "assistant", "error": error, "apiErrorStatus": 400, "isApiErrorMessage": true, "timestamp": now, "message": {"id": "e", "model": "<synthetic>", "content": [{"type": "text", "text": text}]}});
    let hook = json!({"type": "system", "timestamp": now});
    std::fs::write(transcript(home, tree), format!("{line}\n{hook}\n")).unwrap();
}

// The launches on record.
pub fn launches(common: &Path) -> Vec<Value> {
    karo_lane::lane_log::lines_of(&karo_lane_facts::launched::path(common))
}

// The clone whose home is `home` with a word written by hand that the setting does not take, so that no account is named.
pub fn misnamed(home: &Path) {
    keys(home);
    let file = home.join(karo_text::settings_file::SWITCHES);
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, text.replace("\"eli\"", "\"bob\"")).unwrap();
}
