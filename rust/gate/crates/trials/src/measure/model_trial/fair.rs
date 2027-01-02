// What a recorded run read beside its prompt and its commit, taken into the case so that nothing is done by hand (S2614): the change
// that stood uncommitted in its tree, the task's section as it was hashed, the settings today's tools read, and a built gate.
// PROCESS: `CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial`

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_base::sha256;
use karo_records::features::archive::plan_parts;
use karo_records::features::lookup::{dir_named, is_home};
use karo_records::features::task_view;

use super::case::must_git;
use super::{at, compiled, REFLOG};
use crate::measure::text_err;

// What heads a task's section in a plan review's frozen `blocks.md`.
const HEADS: &str = "<!-- block \"the section of ";

// The feature a bundle's `MANIFEST.md` is of, and the hash of the section that a verdict has to send back.
static OF_FEATURE: LazyLock<Regex> =
    LazyLock::new(|| compiled(r"(?m)^# Plan review bundle - ([\w-]+), "));
static ASKED_HASH: LazyLock<Regex> =
    LazyLock::new(|| compiled(r#""section_sha256": "([0-9a-f]{64})""#));
// Where the lane keeps the text of every section a verdict was written on, by its hash, in the common git directory.
const KEPT: &str = "plan-seen";

// A task's section that a frozen bundle asks a verdict on.
pub struct Judged {
    id: String,
    feature: String,
    // as it was hashed, its answers on a process change with it; as the bundle shows it, without them, where no such text is kept
    body: String,
    manifest: PathBuf,
    hash: String,
}

impl Judged {
    // Its feature's directory in `tree`.
    fn dir(&self, tree: &Path) -> Option<PathBuf> {
        dir_named(tree, &self.feature)
    }

    // Its task's own file in `tree`; none where the section stands in the feature's `plan.md`.
    fn file(&self, tree: &Path) -> Option<PathBuf> {
        task_view::file_of(&self.dir(tree)?, &self.id).map(|(file, _)| file)
    }
}

// Where a commit writes how its task came out: the review ledger, the rulings and the histories of the decisions. A replayed check given
// them could read its own answer.
fn tells_the_outcome(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    path.starts_with(".tooling/")
        || path.starts_with("specs/") && path.contains("/rulings/")
        || (path.starts_with("docs/process/") && name.starts_with("history"))
}

// The paths of `listed`, a change's (status, path), that the case does not get: what tells the outcome, the judged tasks' own files (`own`, by
// name), and each task newly filed that no judged section names, since it may be of what the review found. With no section judged nothing tells
// which task the run was on, so all of `specs/` is left out.
fn withheld<'l>(listed: &[(&'l str, &'l str)], judged: &[Judged], own: &[String]) -> Vec<&'l str> {
    let name = |path: &'l str| path.rsplit('/').next().unwrap_or(path);
    let named = |path: &'l str| {
        let id = name(path).trim_end_matches(".md");
        let id = id.rsplit('.').next().unwrap_or(id);
        let mut words = judged
            .iter()
            .flat_map(|j| j.body.split(|c: char| !c.is_alphanumeric()));
        words.any(|w| w == id)
    };
    let filed = |status: &str, path: &'l str| {
        let folder = path.rsplit('/').nth(1).unwrap_or("");
        let task = folder == "tasks" || is_home(folder);
        // a task that only moved, as it closed, is taken away elsewhere
        let moved = || {
            listed
                .iter()
                .any(|(s, p)| *s == "D" && name(p) == name(path))
        };
        task && status == "A" && !moved()
    };
    let of_specs = |status: &str, path: &'l str| {
        judged.is_empty()
            || own.iter().any(|o| o == name(path))
            || filed(status, path) && !named(path)
    };
    let out = listed.iter().filter(|(status, path)| {
        tells_the_outcome(path) || path.starts_with("specs/") && of_specs(status, path)
    });
    out.map(|(_, path)| *path).collect()
}

// The commit that holds what stood uncommitted in `tree` at `started`: the first move its HEAD made after that moment, where it lands
// on a commit of `base`'s own. A tree that was reset or switched first had none, or lost it.
pub fn change_after(tree: &Path, base: &str, started: &str) -> Option<String> {
    let when = at(started);
    let log = must_git(
        tree,
        &["log", "-g", "--date=unix", "--format=%H %gd", "HEAD"],
    )
    .ok()?;
    let after = |line: &&str| {
        let seconds = REFLOG.captures(line).ok().flatten();
        seconds.is_some_and(|c| c[1].parse::<f64>().is_ok_and(|s| s > when))
    };
    // newest first, so the last of those after the start is the first move made
    let sha = log.lines().take_while(after).last()?.split(' ').next()?;
    let parent = must_git(tree, &["rev-parse", &format!("{sha}^")]).ok()?;
    (parent == base).then(|| sha.to_owned())
}

// `change`'s own diff put into the case's checkout, which stands at `base`, and left uncommitted, less what is [`withheld`]. `base`
// need not be its parent: it goes on where it merges cleanly, a clash under `specs/` being left out too. Answers the paths left out.
pub fn apply(
    tree: &Path,
    base: &str,
    change: &str,
    judged: &[Judged],
) -> Result<Vec<String>, String> {
    let from = format!("{change}^");
    let listed = must_git(
        tree,
        &["diff", "--name-status", "--no-renames", &from, change],
    )?;
    let listed: Vec<(&str, &str)> = listed.lines().filter_map(|l| l.split_once('\t')).collect();
    let own: Vec<String> = judged
        .iter()
        .filter_map(|j| Some(j.file(tree)?.file_name()?.to_string_lossy().into_owned()))
        .collect();
    let mut left = withheld(&listed, judged, &own);
    // a conflict in what is left out is no matter, so the merge is judged by what remains unmerged
    let (merged, _) = crate::cohort::git(tree, &["cherry-pick", "--no-commit", change]);
    let unmerged = must_git(tree, &["diff", "--name-only", "--diff-filter=U"])?;
    let clashes = |path: &str| path.starts_with("specs/") && unmerged.lines().any(|u| u == path);
    for (_, path) in &listed {
        if clashes(path) && !left.contains(path) {
            left.push(path);
        }
    }
    let clean = unmerged.lines().all(|u| left.contains(&u)) && (merged || !unmerged.is_empty());
    for path in left.iter().filter(|_| clean) {
        // a file the commit added, which `base` does not hold either, is taken away
        if must_git(tree, &["checkout", "-q", base, "--", path]).is_err() {
            must_git(tree, &["rm", "-q", "-f", "--", path])?;
        }
    }
    if !clean {
        must_git(tree, &["reset", "-q", "--hard", base])?;
        return Err(format!(
            "{change} does not go onto {base}, which the run read"
        ));
    }
    must_git(tree, &["reset", "-q", base])?;
    Ok(left.into_iter().map(str::to_owned).collect())
}

// Each task's section that a frozen bundle asks a verdict on, whole where the repository of `clone` keeps the text that was hashed.
pub fn judged_sections(clone: &Path, inputs: &Path) -> Vec<Judged> {
    let store = karo_text::layout::common_dir(clone).map(|d| d.join(KEPT));
    let mut found = Vec::new();
    for bundle in super::children(inputs) {
        let manifest = bundle.join("MANIFEST.md");
        let asks = std::fs::read_to_string(&manifest).unwrap_or_default();
        let said = |re: &Regex| {
            let c = re.captures(&asks).ok().flatten();
            c.map_or_else(String::new, |c| c[1].to_owned())
        };
        let (feature, hash) = (said(&OF_FEATURE), said(&ASKED_HASH));
        let kept = store
            .as_ref()
            .and_then(|s| std::fs::read_to_string(s.join(format!("{hash}.txt"))).ok())
            .filter(|t| sha256::hex(t.as_bytes()) == hash);
        let text = std::fs::read_to_string(bundle.join("blocks.md")).unwrap_or_default();
        for block in text.split(HEADS).skip(1) {
            let Some((head, body)) = block.split_once('\n') else {
                continue;
            };
            let shown = body.split("<!-- block ").next().unwrap_or(body);
            found.push(Judged {
                id: head.split('"').next().unwrap_or("").to_owned(),
                feature: feature.clone(),
                body: kept.clone().unwrap_or_else(|| shown.to_owned()),
                manifest: manifest.clone(),
                hash: hash.clone(),
            });
        }
    }
    found
}

// Writes each judged section into its task's own file in the case's checkout, under the file's header, which is where a replayed agent
// looks for it. Answers the tasks written; a section of a feature's `plan.md` has no file of its own and is read in the bundle alone.
//
// Where the checkout's section still hashes otherwise than the run was asked to send (no text was kept, or what stands after it in the plan
// differs, and with that its last blank line), the bundle asks for the checkout's own hash, so that the verdict can be recorded.
// PROCESS: `CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial`
pub fn place_sections(tree: &Path, judged: &[Judged]) -> Result<String, String> {
    let mut placed = String::new();
    for j in judged {
        if let Some(file) = j.file(tree) {
            let text = std::fs::read_to_string(&file).map_err(text_err)?;
            let header = text
                .strip_prefix("---\n")
                .and_then(|rest| rest.find("\n---\n"))
                .map_or("", |end| &text[..end + 9]);
            std::fs::write(&file, format!("{header}\n{}", j.body)).map_err(text_err)?;
            let _ = write!(placed, " {}", j.id);
        }
        let plan = j.dir(tree).map(|d| plan_parts::full(&d));
        let sections = karo_os::plan_text::task_sections(&plan.unwrap_or_default());
        let now = sections.get(&j.id).map(|s| sha256::hex(s.as_bytes()));
        if let Some(now) = now.filter(|now| !j.hash.is_empty() && *now != j.hash) {
            let asks = std::fs::read_to_string(&j.manifest).map_err(text_err)?;
            std::fs::write(&j.manifest, asks.replace(&j.hash, &now)).map_err(text_err)?;
        }
    }
    Ok(placed)
}

// Lends the case's checkout each settings file that `clone` tracks and the checkout's commit does not: the case runs today's tools, which
// refuse or misread a tree without the files they read. One the commit holds stays as it is, and git there is told to pass over those
// lent, so that none reads as part of the change. Answers how many.
// PROCESS: `CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial`
pub fn lend_settings(clone: &Path, tree: &Path) -> Result<usize, String> {
    let tracked = |at: &Path| must_git(at, &["ls-files", ".settings"]);
    let (ours, held) = (tracked(clone)?, tracked(tree)?);
    let lacks = |path: &&str| !held.lines().any(|h| h == *path) && !tree.join(path).exists();
    let lent: Vec<&str> = ours.lines().filter(lacks).collect();
    let mut passed = String::new();
    for path in &lent {
        let to = tree.join(path);
        std::fs::create_dir_all(to.parent().unwrap_or(tree)).map_err(text_err)?;
        std::fs::copy(clone.join(path), &to).map_err(text_err)?;
        let _ = writeln!(passed, "/{path}");
    }
    let info = tree.join(".git/info");
    std::fs::create_dir_all(&info).map_err(text_err)?;
    let before = std::fs::read_to_string(info.join("exclude")).unwrap_or_default();
    std::fs::write(info.join("exclude"), before + &passed).map_err(text_err)?;
    Ok(lent.len())
}

// The gate of a case, `<out>/bin/karo-gate`.
pub fn gate_of(out: &Path) -> PathBuf {
    out.join("bin/karo-gate")
}

// Develop's good build of the gate under `tools`, put into the case (a link where one file system holds both, since the build is some
// 90 MB), so that a replayed agent's `make` compiles none. False where there is no good build.
pub fn hand_gate(tools: &Path, out: &Path) -> bool {
    let (good, mine) = (tools.join("good"), gate_of(out));
    if mine.is_file() {
        return true;
    }
    let _ = std::fs::create_dir_all(out.join("bin"));
    let take = |name: &str| {
        let (from, to) = (good.join(name), out.join("bin").join(name));
        std::fs::hard_link(&from, &to).is_ok() || std::fs::copy(&from, &to).is_ok()
    };
    let _ = take("karo-gate.build.json");
    take("karo-gate")
}

#[cfg(test)]
mod reached_tests {
    use super::*;

    // Catches a bundle cut off in the head of a section read as a section.
    // Asserts CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial.
    #[test]
    fn a_section_cut_off_in_its_head_is_none() {
        let inputs = crate::checks::scratch("trial-cut-off");
        let bundle = inputs.join("bundle");
        std::fs::create_dir(&bundle).unwrap();
        let whole = format!("{HEADS}S1\" -->\nits text\n");
        std::fs::write(bundle.join("blocks.md"), format!("{whole}{HEADS}S2")).unwrap();
        let found = judged_sections(&inputs, &inputs);
        let ids: Vec<&str> = found.iter().map(|j| j.id.as_str()).collect();
        assert_eq!(ids, ["S1"]);
    }
}
