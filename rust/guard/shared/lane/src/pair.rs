// THE TWO PROJECTS WORKED AT ONCE: the tools' own, and the one the setting `other` of its `.settings/project/projects.toml` names. One
// scheduler starts the builders of both, the factory's runner, under one builder count and on one account, so what is counted or set for
// one of the two asks here for the other. With no other named, and in a repository that is neither, there is no pair and each reads its own.
// PROCESS: `POOL_TREES_KEPT_BUSY.two_projects_one_scheduler`

use std::path::{Path, PathBuf};

use karo_lane_facts::knobs::{clone_of, record};
use karo_project::projects::Projects;

// The git common directories of the two.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pair {
    pub factory: PathBuf,
    pub other: PathBuf,
    // the other one's name in the list
    pub name: String,
}

impl Pair {
    // The one of the two that `common` is not.
    #[must_use]
    pub fn beside(&self, common: &Path) -> &Path {
        if self.is_other(common) {
            &self.factory
        } else {
            &self.other
        }
    }

    // Whether `common` is the other project's, by its path or by its folder.
    #[must_use]
    pub fn is_other(&self, common: &Path) -> bool {
        same(common, &self.other)
    }
}

fn same(a: &Path, b: &Path) -> bool {
    a == b
        || a.canonicalize()
            .is_ok_and(|a| b.canonicalize().is_ok_and(|b| a == b))
}

// The pair that the project of `common` is one of; none where it is in no pair, or the list does not read, which the guards say
// (`karo_hooks`' `worked`).
#[must_use]
pub fn of(common: &Path) -> Option<Pair> {
    of_factory(common, crate::tiers::serving().as_deref())
}

// [`of`] with the main checkout the running tools serve given. A program built in a tree of the factory's names none, and is asked of
// the factory alone: its own checkout then holds the list.
#[must_use]
pub fn of_factory(common: &Path, serving: Option<&Path>) -> Option<Pair> {
    let clone = clone_of(common);
    let factory = serving.unwrap_or(&clone);
    let list = Projects::of_tree(factory).ok()?;
    let [own, other] = list.worked()[..] else {
        return None;
    };
    let git = |p: &Path| p.join(".git");
    let pair = Pair {
        factory: git(&own.path),
        other: git(&other.path),
        name: other.name.clone(),
    };
    [&pair.factory, &pair.other]
        .iter()
        .any(|c| same(common, c))
        .then_some(pair)
}

// The clone whose record holds the setting `name` for the project of `common`: its own, or the factory's where it is the other one worked
// and its record names none.
#[must_use]
pub fn set_in(common: &Path, name: &str) -> PathBuf {
    set_for(common, name, of(common).as_ref())
}

#[must_use]
pub fn set_for(common: &Path, name: &str, pair: Option<&Pair>) -> PathBuf {
    let own = clone_of(common);
    let unset = |p: &&Pair| p.is_other(common) && record(&own).is_ok_and(|r| !r.contains_key(name));
    pair.filter(unset).map_or(own, |p| clone_of(&p.factory))
}

// The project whose runner is to start none, since the factory's starts its builders: the other one of a pair, while the factory's own
// builders are the runner's to start.
#[must_use]
pub fn scheduled_for(common: &Path) -> bool {
    of(common).is_some_and(|p| scheduled(common, &p))
}

#[must_use]
pub fn scheduled(common: &Path, pair: &Pair) -> bool {
    pair.is_other(common) && crate::tiers::run_dispatches(&pair.factory)
}

#[cfg(test)]
mod tests;
