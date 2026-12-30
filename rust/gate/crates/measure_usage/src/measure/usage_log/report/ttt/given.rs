// WHICH LINES A SEARCH GAVE: whether a read of line ranges had to wait for the line numbers that the answer before it printed.

use super::calls::parts;

// The ranges of lines that the command `part` prints with sed, `185,300p` each. One from the first line on needs no number of a search.
fn ranges(part: &str) -> Vec<(usize, usize)> {
    let words = part.split(|c: char| !(c.is_ascii_alphanumeric() || c == ','));
    let range = |w: &str| {
        let (from, to) = w.strip_suffix('p')?.split_once(',')?;
        Some((from.parse().ok()?, to.parse().ok()?))
    };
    words.filter_map(range).filter(|r| r.0 > 1).collect()
}

// The file and the number that a search's answer has before a line, `a.rs:12:` or `12:`, with `=` for the line of a function's name; a search
// of one file names none. The lines around a match, `a.rs-12-`, are not read: a date in a path looks the same. A time, `18:48:17`, is none.
fn numbered(line: &str) -> Option<(&str, usize)> {
    [':', '='].into_iter().find_map(|sep| {
        let (first, rest) = line.split_once(sep)?;
        if let Ok(n) = first.parse() {
            return (!rest.starts_with(|c: char| c.is_ascii_digit())).then_some(("", n));
        }
        let (n, _) = rest.split_once(sep)?;
        let file = first.rsplit('/').next()?;
        let path = !first.contains(char::is_whitespace);
        Some((file, n.parse().ok()?)).filter(|_| path)
    })
}

// Whether `asked` reads a range that holds a line whose number the answer `text` to the commands `search` printed, of the same file, and
// nothing `said` before had. Such a read uses no new name, and yet it could not have gone with the search (S3151). Each range is held to the
// file of its own command, by the file's name; one that names none, `sed -n 5,9p $f`, to any that `asked` names.
// PROCESS: TASK_USAGE_LOGGED.ttt_together_stands_together
pub fn gave_lines(asked: &str, (search, text): (&str, &str), said: &str) -> bool {
    let lines: Vec<_> = text
        .lines()
        .filter_map(|l| numbered(l).map(|(file, n)| (l, file, n)))
        .collect();
    parts(asked).iter().any(|part| {
        let ranges = ranges(part);
        let named = |w: &&str| w.contains('.') && !w.ends_with('.');
        let apart = |c: char| c.is_whitespace() || "/'\";=()".contains(c);
        let names = |of: &str| -> Vec<String> {
            let of = of.split(apart).filter(named);
            of.map(str::to_owned).collect()
        };
        let own = Some(names(part)).filter(|own| !own.is_empty());
        let files = own.unwrap_or_else(|| names(asked));
        // a search of one file prints no name: it is that file's where the search named it
        let of = |file: &str| match file {
            "" => files.iter().any(|f| search.contains(f.as_str())),
            file => files.iter().any(|f| f == file),
        };
        let within = |n: usize| ranges.iter().any(|(from, to)| (*from..=*to).contains(&n));
        let mut lines = lines.iter();
        lines.any(|(line, file, n)| within(*n) && of(file) && !said.contains(line))
    })
}
