// A FILING'S FOLLOW PARENTS: the tasks that a `make pool-run FOLLOW=1` list counts a filing as a follow-up of. They are the tasks its
// pool tree is held for, and those `OF=` names.

use std::path::Path;

use super::Env;

// The filing's parents, each as `<feature key> T<n>`: the tasks the pool tree at `root` is held for, none where it is no held pool tree,
// and after them those `env` names by `OF=`.
pub(super) fn parents(common: &Path, root: &Path, env: Env) -> Vec<String> {
    let same =
        |t: &Path| t == root || std::fs::canonicalize(t).ok() == std::fs::canonicalize(root).ok();
    karo_text::builder_pool::read(common)
        .into_iter()
        .filter(|t| !t.free() && same(&t.tree))
        .flat_map(|t| {
            let key = crate::builder_tree::feature_key(&t.feature);
            t.tasks.into_iter().map(move |id| format!("{key} {id}"))
        })
        .chain(super::designated::of(env).unwrap_or_default())
        .collect()
}
