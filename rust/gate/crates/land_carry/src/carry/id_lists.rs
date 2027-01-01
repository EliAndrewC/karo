// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped
// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.task_file_by_id
// The header of a task's own file, merged by field: each field is one line under a name of its own, so two sides that each set another
// field have said nothing of each other's, though git's text merge stops on lines side by side. A field one side changed is that side's.
// `waits-on:` and `touches:` are lists of words: each side's additions are kept, and what either took out is gone. What is merged is laid
// on all three sides before the text merge, at one place, so that the sides differ in the rest alone. Any other field that both sides
// changed is left as each has it, and the text merge stops on it.

use std::collections::BTreeSet;

use karo_records::features::task_file::{split, written, TOUCHES};

// The rule's name, as the carry's last line gives it.
pub const LISTS: &str = "its header by field";

const FIELDS: [&str; 2] = ["waits-on", TOUCHES];

// A list's words, parted by commas, spaces or both.
fn words(list: &str) -> Vec<&str> {
    let parted = list.split(|c: char| c == ',' || c.is_whitespace());
    parted.filter(|w| !w.is_empty()).collect()
}

// One list merged as a set, ours first, each word once; parted by commas where ours is, or theirs where ours has no word.
fn union(base: &str, ours: &str, theirs: &str) -> String {
    let [was, mine, yours] = [base, ours, theirs].map(words);
    let mut all: Vec<&str> = Vec::new();
    for word in mine.iter().chain(&yours) {
        let gone = was.contains(word) && !(mine.contains(word) && yours.contains(word));
        if !gone && !all.contains(word) {
            all.push(word);
        }
    }
    let style = if mine.is_empty() { theirs } else { ours };
    all.join(if style.contains(',') { ", " } else { " " })
}

// One field merged from its value in the base, ours and theirs, "" where a side lacks it; `None` where both changed it and it is no list.
fn field(key: &str, [base, ours, theirs]: [&str; 3]) -> Option<String> {
    if ours == theirs || theirs == base {
        Some(ours.to_owned())
    } else if ours == base {
        Some(theirs.to_owned())
    } else {
        FIELDS.contains(&key).then(|| union(base, ours, theirs))
    }
}

// The three sides of a task's file - base, ours, theirs - with each field they differ in merged and laid on all of them; `None` where
// no field they differ in can be, or a header does not read or gives a field twice.
pub fn laid(sides: &[String]) -> Option<Vec<String>> {
    let mut parts = Vec::new();
    for side in sides {
        let (fields, rest) = split(side).ok()?;
        let names: BTreeSet<&str> = fields.iter().map(|f| f.0).collect();
        if names.len() < fields.len() {
            return None;
        }
        parts.push((fields, rest));
    }
    let mut keys: Vec<&str> = Vec::new();
    for (key, _) in parts[1].0.iter().chain(&parts[2].0).chain(&parts[0].0) {
        if !keys.contains(key) {
            keys.push(key);
        }
    }
    let mut merged = Vec::new();
    for key in keys {
        let of = [0, 1, 2].map(|n: usize| {
            let found = parts[n].0.iter().find(|(k, _)| *k == key);
            found.map_or("", |f| f.1)
        });
        if of[0] != of[1] || of[0] != of[2] {
            merged.extend(field(key, of).map(|value| (key, value)));
        }
    }
    if merged.is_empty() {
        return None;
    }
    // each field stands after the field it follows in ours, else in theirs, on every side that has that field
    for (key, value) in &merged {
        let after = [1, 2].into_iter().find_map(|n: usize| {
            let fields = &parts[n].0;
            let at = fields.iter().position(|(k, _)| k == key)?;
            Some(at.checked_sub(1).map_or("", |before| fields[before].0))
        });
        for (fields, _) in &mut parts {
            fields.retain(|(k, _)| k != key);
            let before = fields.iter().position(|(k, _)| Some(*k) == after);
            let at = before.map_or(fields.len(), |n| n + 1);
            fields.insert(at, (*key, value.as_str()));
        }
    }
    let texts = parts.iter();
    Some(
        texts
            .map(|(fields, rest)| written(fields, rest.strip_prefix('\n').unwrap_or(rest)))
            .collect(),
    )
}

#[cfg(test)]
mod tests;
