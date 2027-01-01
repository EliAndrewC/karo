// PROCESS: COVERAGE_FLOOR_FULL.own_lines_own_tests
// The lines no test reaches, told with what stands there: under each function's name, each line's number, what was not run and its
// code, so that whoever fills coverage reads no file to learn where to begin (538 T28). The coverage run's red says them
// (`karo_gate_rustc`), and so does the list a coverage task's brief names (`karo_gate_task_brief`).

use std::collections::BTreeSet;
use std::fmt::Write as _;

// What every line of an annotation opens with. The lane reads no red unit from such a line (`lane_base/src/attribute.rs`), since the
// code it quotes may hold any words.
pub const MARK: &str = "  ~ ";

// `src` with each comment and each literal's inside blanked, its line breaks kept, so that a brace or a `|` found in it is code's.
fn code_only(src: &str) -> String {
    let s: Vec<char> = src.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    let at = |i: usize| s.get(i).copied().unwrap_or('\0');
    while i < s.len() {
        let end = if at(i) == '/' && at(i + 1) == '/' {
            (i..s.len()).find(|&j| at(j) == '\n').unwrap_or(s.len())
        } else if at(i) == '/' && at(i + 1) == '*' {
            let (mut j, mut deep) = (i + 2, 1);
            while j < s.len() && deep > 0 {
                let opens = at(j) == '/' && at(j + 1) == '*';
                let closes = at(j) == '*' && at(j + 1) == '/';
                deep += i32::from(opens) - i32::from(closes);
                j += if opens || closes { 2 } else { 1 };
            }
            j
        } else if at(i) == 'r' && (at(i + 1) == '"' || at(i + 1) == '#') {
            let hashes = (i + 1..s.len()).take_while(|&j| at(j) == '#').count();
            let open = i + 1 + hashes;
            if at(open) == '"' {
                let closes = |j: usize| at(j) == '"' && (1..=hashes).all(|k| at(j + k) == '#');
                (open + 1..s.len())
                    .find(|&j| closes(j))
                    .map_or(s.len(), |j| j + 1 + hashes)
            } else {
                i
            }
        } else if at(i) == '"' || (at(i) == '\'' && (at(i + 1) == '\\' || at(i + 2) == '\'')) {
            let mut j = i + 1;
            while j < s.len() && at(j) != at(i) {
                j += if at(j) == '\\' { 2 } else { 1 };
            }
            j + 1
        } else {
            i
        };
        if end > i {
            let blank = s[i..end.min(s.len())].iter();
            out.extend(blank.map(|&c| if c == '\n' { '\n' } else { ' ' }));
            i = end;
        } else {
            out.push(s[i]);
            i += 1;
        }
    }
    out
}

// Each function of `code` (`code_only`'s): its first and last line and its name.
fn functions(code: &str) -> Vec<(u32, u32, String)> {
    let (mut out, mut open) = (Vec::new(), Vec::new());
    // a `fn` whose body has not opened, and the brackets open in its signature
    let mut waiting: Option<(u32, String)> = None;
    let (mut line, mut deep, mut inside, mut word, mut named) =
        (1_u32, 0_u32, 0_u32, String::new(), false);
    for c in code.chars().chain(['\n']) {
        if c.is_alphanumeric() || c == '_' {
            word.push(c);
            continue;
        }
        if !word.is_empty() {
            if named {
                waiting = Some((line, word.clone()));
                inside = 0;
            }
            named = word == "fn";
            word.clear();
        }
        match c {
            '\n' => line += 1,
            '(' | '[' => inside += 1,
            ')' | ']' => inside = inside.saturating_sub(1),
            ';' if inside == 0 => waiting = None,
            '{' => {
                deep += 1;
                if let Some((from, name)) = waiting.take() {
                    open.push((deep, from, name));
                }
            }
            '}' => {
                if open.last().is_some_and(|(d, ..)| *d == deep) {
                    if let Some((_, from, name)) = open.pop() {
                        out.push((from, line, name));
                    }
                }
                deep = deep.saturating_sub(1);
            }
            _ => {}
        }
    }
    out
}

// Whether a closure opens on the line `code`: a `|..|` where a value begins, which a `||` or an `|` between two values is not.
fn closure(code: &str) -> bool {
    code.match_indices('|').any(|(at, _)| {
        let before = code[..at].trim_end();
        let begins = before.ends_with(['(', ',', '=', '{']) || before.ends_with("move");
        begins && code[at + 1..].contains('|')
    })
}

// The entries of `lines` of the source `src`, a line each after [`MARK`]. `never_called` holds the lines that ran themselves while a
// closure or a function opening on them never did, as a coverage report tells; with no report it is empty, and an entry says only
// that a closure stands there.
#[must_use]
pub fn annotate(src: &str, lines: &[u32], never_called: &BTreeSet<u32>) -> String {
    let code = code_only(src);
    let blanked: Vec<&str> = code.lines().collect();
    let written: Vec<&str> = src.lines().collect();
    let found = functions(&code);
    let mut out = String::new();
    let mut last = None;
    for &n in lines {
        let at = (n as usize).wrapping_sub(1);
        let (Some(text), Some(bare)) = (written.get(at), blanked.get(at)) else {
            continue;
        };
        let holder = found
            .iter()
            .filter(|(from, to, _)| (*from..=*to).contains(&n))
            .max_by_key(|(from, ..)| *from)
            .map_or("outside any function", |(.., name)| name);
        if last != Some(holder) {
            let _ = writeln!(out, "{MARK}in {holder}:");
            last = Some(holder);
        }
        let what = match (never_called.contains(&n), closure(bare)) {
            (true, true) => "closure never called",
            (true, false) => "function never called",
            (false, true) => "not run, holds a closure",
            (false, false) => "not run",
        };
        let _ = writeln!(out, "{MARK}{n} [{what}] {}", text.trim());
    }
    out
}

#[cfg(test)]
mod tests;
