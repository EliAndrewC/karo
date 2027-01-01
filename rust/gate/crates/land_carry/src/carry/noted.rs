// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.task_file_by_id
// A task's own file is written by two hands: a filing adds notes, and words of the GM's, above its plan section while a builder fills the
// section. git reads the two as one passage both changed, since nothing unchanged stands between them but a blank line. Three things are
// told apart in such a passage:
//
// - notes folded in, each a line `folded in: ...` that stands alone: both sides' are kept, each once, and the rest is settled as if they
//   were not there;
// - what stands above the plan section's heading, and the section: each is settled by itself ([`halves`]);
// - whole paragraphs that one side only added beside a paragraph the other changed ([`beside`]): with one unchanged line more between them
//   git would keep both. Two paragraphs added at one place stop, as their order can matter.

use super::added::hunks;

// The rule's name, as the carry's last line gives it.
pub const NOTES: &str = "its notes, added paragraphs and plan section each by itself";

fn note(line: &str) -> bool {
    line.starts_with(' ') && line.trim_start().starts_with("folded in: ")
}

// Whether `path` is one task's own file.
pub fn is_task(path: &str) -> bool {
    path.starts_with("specs/")
        && (path.contains("/tasks/") || path.contains("/standalone-tasks/"))
        && path.ends_with(".md")
}

// A side's notes, and the rest of its lines less the blank ones around them.
fn parted(side: &str) -> (Vec<&str>, &str) {
    let of: Vec<&str> = side.lines().filter(|l| note(l)).collect();
    let rest = side
        .split_inclusive('\n')
        .skip_while(|l| note(l) || l.trim().is_empty())
        .map(str::len)
        .sum::<usize>();
    (of, side[side.len() - rest..].trim_end())
}

// `text`, the diff3 merge of a task's file whose sides - base, ours, theirs - are `files`, each conflict settled as above; `None` where any is
// of anything else.
pub fn merged(text: &str, files: &[String]) -> Option<String> {
    hunks(text, &mut |sides| {
        let sides = sides.each_ref().map(String::as_str);
        let settled = notes(sides).or_else(|| halves(files, sides));
        settled
            .or_else(|| apart(files, sides))
            .ok_or_else(String::new)
    })
    .ok()
}

// The passage settled above its plan section's heading and from it on, each by itself; `None` where a side has no such heading.
fn halves(files: &[String], sides: [&str; 3]) -> Option<String> {
    let mut parts = [[""; 3]; 2];
    for (n, side) in sides.iter().enumerate() {
        let at = if side.starts_with("### ") {
            0
        } else {
            side.find("\n### ")? + 1
        };
        (parts[0][n], parts[1][n]) = side.split_at(at);
    }
    let [above, section] = parts.map(|half| match half {
        [ours, base, theirs] if theirs == base || theirs == ours => Some(ours.to_owned()),
        [ours, base, theirs] if ours == base => Some(theirs.to_owned()),
        half => apart(files, half),
    });
    Some(above? + &section?)
}

// A passage in which one side, either of them, only added whole paragraphs; `files` are the whole sides, in git's order.
fn apart(files: &[String], [ours, base, theirs]: [&str; 3]) -> Option<String> {
    let [was, mine, yours] = [0, 1, 2].map(|n: usize| files[n].as_str());
    beside([ours, base, theirs], [was, yours]).or_else(|| beside([theirs, base, ours], [was, mine]))
}

// What `side` has before and after the whole of `base`, each set apart from it by a blank line; `None` where it changed `base` too.
fn around<'t>(side: &'t str, base: &str) -> Option<(&'t str, &'t str)> {
    let (before, after) = side.split_once(base).filter(|_| !base.trim().is_empty())?;
    let clear = (before.is_empty() || before.ends_with("\n\n") || base.starts_with('\n'))
        && (after.is_empty() || after.starts_with('\n') || base.ends_with("\n\n"));
    clear.then_some((before, after))
}

// How often `side` has the paragraph `words`.
fn times(side: &str, words: &str) -> usize {
    side.split("\n\n").filter(|p| p.trim() == words).count()
}

// `words`, added paragraphs, where the other side, whose whole file is `other`, put in none of them itself beside what the whole `base`
// has, and nothing where it put in them all, as a builder does who copies what was filed; `None` where it put in some.
fn unheld<'t>(words: &'t str, base: &str, other: &str) -> Option<&'t str> {
    let mut all = words.split("\n\n").map(str::trim).filter(|p| !p.is_empty());
    let held = |p: &str| times(other, p) > times(base, p);
    match all.clone().filter(|p| held(p)).count() {
        0 => Some(words),
        _ => all.all(held).then_some(""),
    }
}

// The paragraphs `adds` put around `base`, kept around what `other` made of it, less those `other` has of its own at another place of the
// file ([`unheld`]); `whole` is the file in the base and on `other`'s side. `None` where `adds` did more than that, or both added at one place.
fn beside([adds, base, other]: [&str; 3], whole: [&str; 2]) -> Option<String> {
    let (before, after) = around(adds, base)?;
    if other.trim().is_empty() {
        return None;
    }
    let [before, after] = [before, after].map(|words| unheld(words, whole[0], whole[1]));
    let (before, after) = (before?, after?);
    let (above, below) = around(other, base).unwrap_or_default();
    let twice =
        (!before.is_empty() && !above.is_empty()) || (!after.is_empty() && !below.is_empty());
    (!twice).then(|| format!("{before}{other}{after}"))
}

// A passage of notes and one side's other lines; `None` where it is of anything else.
fn notes([ours, base, theirs]: [&str; 3]) -> Option<String> {
    let [(mine, a), (was, b), (yours, c)] = [ours, base, theirs].map(|side| parted(side));
    let rest = if c == b || c == a {
        a
    } else if a == b {
        c
    } else {
        return None;
    };
    // a note among the other lines is no note laid under the box
    if [a, b, c].iter().any(|side| side.lines().any(note)) || (mine.is_empty() && yours.is_empty())
    {
        return None;
    }
    let left = |side: &[&str], n: &&str| was.contains(n) && !side.contains(n);
    let mut notes: Vec<&str> = mine.iter().copied().filter(|n| !left(&yours, n)).collect();
    for n in yours.iter().filter(|n| !left(&mine, n)) {
        if !notes.contains(n) {
            notes.push(n);
        }
    }
    let notes: String = notes.iter().flat_map(|n| [*n, "\n"]).collect();
    Some(match (notes.is_empty(), rest.is_empty()) {
        (_, true) => notes,
        (true, false) => format!("{rest}\n"),
        (false, false) => format!("{notes}\n{rest}\n"),
    })
}

#[cfg(test)]
mod tests;
