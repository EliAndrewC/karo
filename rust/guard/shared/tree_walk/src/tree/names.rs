// The one name of a place that has two. A project worked on stands by its path and by its folder on the laptop, and git writes down one of
// them. A call's words are renamed before the guards read it (`karo_hooks::worked`), but a relative word or a variable names the place
// only once the walk has joined it, so what the walk gives is renamed too.
// PROCESS: NO_MACHINE_PATH_IN_CODE.no_machine_constant

use std::cell::RefCell;

use super::Walk;

thread_local! {
    // each name git does not use, and the one it does
    static NAMES: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
}

// The names this thread's walks give from now on, each pair the name to give up and the one to give.
pub fn name_places(names: Vec<(String, String)>) {
    NAMES.set(names);
}

// `place` by the name git gives.
pub(super) fn by_git(place: &mut String) {
    let new = NAMES.with_borrow(|names| {
        names.iter().find_map(|(from, to)| {
            let rest = place.strip_prefix(from.as_str())?;
            (rest.is_empty() || rest.starts_with('/')).then(|| format!("{to}{rest}"))
        })
    });
    if let Some(new) = new {
        *place = new;
    }
}

// `walk` with every place it holds by the name git gives.
pub(super) fn walk_by_git(mut walk: Walk) -> Walk {
    for t in &mut walk.targets {
        let known = t.path.iter_mut().chain(&mut t.at);
        known
            .chain(&mut t.elsewhere)
            .chain(&mut t.begun)
            .for_each(by_git);
    }
    for g in &mut walk.gits {
        let places = g.at.iter_mut().chain(&mut g.named);
        places.chain(&mut g.out).for_each(by_git);
    }
    walk.final_dir.iter_mut().for_each(by_git);
    walk
}

#[cfg(test)]
mod tests {
    use super::super::{walk, written::written};

    // Catches a place that a `cd`, a variable or git's own words reach given by the name git does not use, another folder whose name begins
    // with it renamed, and the places changed under a guard that judges its main checkout by each name.
    // Asserts NO_MACHINE_PATH_IN_CODE.no_machine_constant.
    #[test]
    fn a_place_reached_by_a_relative_word_or_a_variable_has_the_name_git_gives() {
        super::name_places(vec![("/h/karo".to_owned(), "/karo".to_owned())]);
        let path = |cmd: &str, main: &str| {
            let found = walk(cmd, Some("/"), main, "/u").targets;
            found.last().and_then(|t| t.path.clone()).unwrap()
        };
        for (cmd, at) in [
            ("cd /h && rm -rf karo/b1", "/karo/b1"),
            ("H=/h; rm -rf $H/karo", "/karo"),
            ("cd /h && rm karo-old/a", "/h/karo-old/a"),
            ("cd /h && rm setting/a", "/h/setting/a"),
        ] {
            assert_eq!(path(cmd, ""), at, "{cmd}");
        }
        assert_eq!(path("cd /h && rm karo/a", "/karo"), "/h/karo/a");
        let git = walk("cd /h/karo && git -C w log", Some("/"), "", "/u");
        assert_eq!(git.gits[0].at.as_deref(), Some("/karo/w"));
        assert_eq!(git.final_dir.as_deref(), Some("/karo"));
        assert_eq!(
            written("cd /h && git restore karo/a.md", "/", "/u")[0],
            "/karo/a.md"
        );
    }
}
