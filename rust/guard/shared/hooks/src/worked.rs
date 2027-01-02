// The projects the tools are told to work on, as the guards ask them. A place in one, by the project's path, by its folder on the laptop or through a link to either, is that project's and is judged as if named by the
// project's path; every other place is judged by where it leads. The list is the tools' own (`karo_project::projects`): a project's tree
// may hold one from before the tools had a repository of their own, so its main checkout is never asked in their place.
//
// Guards compare places as text, most of them with what git wrote down. So a call is judged by the one name of a project that git gives
// (`Named`), whichever of the two it was typed with, before the first guard reads it, and the walk of a command gives the places it finds
// by that name.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.never_read_as_unset

use std::path::{Path, PathBuf};

use serde_json::Value;

use karo_base::kept_tree::MARK;
use karo_project::projects::{resolve, Project, Projects};

// The list as a guard has it. One that cannot be read works no project, so that every folder of the laptop's stays held.
#[derive(Default)]
pub struct Worked {
    list: Option<Projects>,
    // why the tools' own tree gave no list
    pub broken: Option<String>,
}

impl Worked {
    // The list for this process: that of the main checkout its kept build serves, or for any other build of the tree it was told.
    #[must_use]
    pub fn here() -> Self {
        let exe = std::env::current_exe().unwrap_or_default();
        let served = std::fs::read_to_string(exe.with_file_name(MARK)).ok();
        Self::served(served.as_deref())
    }

    // [`Self::here`] with `served`, the mark a kept build has beside it.
    fn served(served: Option<&str>) -> Self {
        let told = served.map(str::trim_end).map(str::to_owned);
        let tree = told.or_else(|| karo_text::env::opt("KARO_GUARD_TREE"));
        tree.map_or_else(Self::default, |t| Self::of(Path::new(&t)))
    }

    // The list of the tree at `root`; a tree that is not the tools', a suite's fixture say, works nothing and says nothing.
    #[must_use]
    pub fn of(root: &Path) -> Self {
        match Projects::of_tree(root) {
            Ok(list) => Self {
                list: Some(list),
                broken: None,
            },
            Err(why) => Self {
                list: None,
                broken: root.join("rust/Cargo.toml").is_file().then_some(why),
            },
        }
    }

    fn find(&self, place: &str) -> Option<(&Project, PathBuf)> {
        let list = self.list.as_ref()?;
        let (project, named) = list.find(Path::new(place))?;
        list.worked().contains(&project).then_some((project, named))
    }

    // `place` as named by the path of the worked project it is in; None for a place in none.
    #[must_use]
    pub fn named(&self, place: &str) -> Option<String> {
        let (_, named) = self.find(place)?;
        Some(named.to_string_lossy().into_owned())
    }

    // The names of `place`, a main checkout say: by a worked project's path and by its folder, or `place` alone.
    #[must_use]
    pub fn names(&self, place: &str) -> Vec<String> {
        let Some((p, named)) = self.find(place) else {
            return vec![place.to_owned()];
        };
        let inside = named.strip_prefix(&p.path).unwrap_or(&named);
        // collected, since a join with nothing would end it in `/`
        let under = |top: &Path| {
            top.components()
                .chain(inside.components())
                .collect::<PathBuf>()
        };
        [&p.path, &p.folder]
            .map(|n| under(n).to_string_lossy().into_owned())
            .to_vec()
    }
}

// The keys of a call's input that hold a place or a command.
const WORDS: [&str; 3] = ["command", "file_path", "notebook_path"];

// A call's words as typed beside the same words by the names git gives, a pair for each line that names a project otherwise.
#[derive(Default)]
pub struct Named(Vec<(String, String)>);

impl Named {
    // `input` with every place in a worked project named as git names it: by its path, or by its folder while the path is a link to it.
    pub fn of(input: &mut Value) -> Self {
        let worked = Worked::here();
        let renames = worked.list.iter().flat_map(Projects::worked).map(|p| {
            let linked = p.path != p.folder && resolve(&p.path) == p.folder;
            let names = [&p.path, &p.folder].map(|n| n.to_string_lossy().into_owned());
            let [path, folder] = names;
            if linked {
                (path, folder)
            } else {
                (folder, path)
            }
        });
        let renames: Vec<(String, String)> = renames.collect();
        karo_tree_walk::tree::name_places(renames.clone());
        let mut typed = Vec::new();
        let mut name = |value: &mut Value| {
            let Some(text) = value.as_str() else {
                return;
            };
            let lines = text.split('\n').map(|line| {
                let new = renames
                    .iter()
                    .fold(line.to_owned(), |l, (from, to)| renamed(&l, from, to));
                if new != line {
                    typed.push((line.to_owned(), new.clone()));
                }
                new
            });
            *value = lines.collect::<Vec<_>>().join("\n").into();
        };
        input.get_mut("cwd").into_iter().for_each(&mut name);
        if let Some(call) = input.get_mut("tool_input") {
            for key in WORDS {
                call.get_mut(key).into_iter().for_each(&mut name);
            }
        }
        Self(typed)
    }

    // A call's words that a guard rewrote, each line it left alone as it was typed: a heredoc's text is the session's own, and a file
    // tool takes the file by the name it was read by.
    pub fn typed(&self, call: &mut Value) {
        for key in WORDS {
            let Some(text) = call.get(key).and_then(Value::as_str) else {
                continue;
            };
            let as_typed = |line| self.0.iter().find(|(_, new)| new == line);
            let lines = text
                .split('\n')
                .map(|l| as_typed(l).map_or(l, |(typed, _)| typed));
            call[key] = lines.collect::<Vec<_>>().join("\n").into();
        }
    }
}

// `line` with the place `from` named `to` wherever it stands as a whole place or opens one.
fn renamed(line: &str, from: &str, to: &str) -> String {
    let part = |c: char| c.is_alphanumeric() || "._-".contains(c);
    let mut out = String::new();
    let mut rest = line;
    while let Some(at) = rest.find(from) {
        let (before, after) = (&rest[..at], &rest[at + from.len()..]);
        let last = before.chars().last().or_else(|| out.chars().last());
        let whole = !last.is_some_and(|c| part(c) || c == '/') && !after.starts_with(part);
        out += before;
        out += if whole { to } else { from };
        rest = after;
    }
    out + rest
}

#[cfg(test)]
mod tests;
