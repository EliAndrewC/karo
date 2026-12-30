// PROCESS: FILE_LINE_CAP.over_bar_refused
// The name a changed line changes (`changed_name`): its function's, its item's or its type's, and its kind.

use super::*;

// An item's opening, its name captured: a type, a constant, a static, a module, a macro or a function; never a field's type
// (`&'static str`, `*const u8`).
static ITEM: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?<!['*])\b(?:struct|enum|union|trait|type|const|static|mod)\s+(?!fn\b)(\w+)|\bmacro_rules!\s*(\w+)|\bfn\s+(\w+)",
    )
});
// A type's opening, whose fields or variants its braces or parentheses hold.
static HOLDER: LazyLock<Regex> =
    LazyLock::new(|| re(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:struct|enum|union)\s"));

// A macro's call opening a block, whose items it declares (`thread_local! {`).
static BLOCK: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*(?:\w+::)*\w+!\s*\{"));

// A line outside every function that changes nothing a test can see past the compile: a `use`, a `mod x;`, an `impl` line, a crate
// attribute or a lone brace.
static INERT: LazyLock<Regex> = LazyLock::new(|| {
    re(r"^\s*(?:(?:pub(?:\([^)]*\))?\s+)?(?:use\s|mod\s+\w+\s*;)|impl\b|#!\[|[{}()\];,]*\s*$)")
});

// Is line `j` of `source` a plain `pub` declaration, one another crate can name?
pub(super) fn public(source: &Source, j: usize) -> bool {
    source.code[j].trim_start().starts_with("pub ")
}

// A changed name: whether another crate can name it (`pub`), whether it is a function's, reached only where it is called, and
// whether it is one no method call names - a reached function taking no `self`; a changed name is never marked so, which errs toward
// running more.
#[derive(Clone, Copy, Default)]
pub(super) struct Kind {
    pub(super) public: bool,
    pub(super) func: bool,
    pub(super) selfless: bool,
}

// A changed line's name, its kind and its module.
pub(super) type Name = (String, Kind, String);

// The item opening on line `j` of `source` from byte `from` on, where one does.
fn name_at(source: &Source, j: usize, from: usize) -> Option<Name> {
    let code = &source.code[j][from..];
    let caps = ITEM.captures(code).ok()??;
    let (name, func) = match (caps.get(1).or_else(|| caps.get(2)), caps.get(3)) {
        (Some(item), _) => (item, false),
        (None, f) => (f?, true),
    };
    let kind = Kind {
        public: code.trim_start().starts_with("pub "),
        func,
        selfless: false,
    };
    Some((name.as_str().to_owned(), kind, source.modules[j].clone()))
}

// Does line `i` lie in a `use` declaration, its first line to its `;`?
fn in_use(code: &[String], i: usize) -> bool {
    (0..=i)
        .rev()
        .take_while(|j| *j == i || !code[*j].contains(';'))
        .any(|j| USE.is_match(&code[j]).unwrap_or(false))
}

// The line and byte of the first text past the attributes opening at line `at`, the blank lines between skipped.
fn past_attributes(code: &[String], at: usize) -> Option<(usize, usize)> {
    let mut depth = 0usize;
    for (j, line) in code.iter().enumerate().skip(at) {
        for (from, c) in line.char_indices() {
            match c {
                '[' => depth += 1,
                '(' | '{' if depth > 0 => depth += 1,
                ']' | ')' | '}' if depth > 0 => depth -= 1,
                c if depth == 0 && c != '#' && !c.is_whitespace() => return Some((j, from)),
                _ => {}
            }
        }
    }
    None
}

// The first line of the attribute line `i` lies in, where it lies in one.
fn attribute_of(code: &[String], i: usize) -> Option<usize> {
    let start = (0..=i)
        .rev()
        .find(|j| code[*j].trim_start().starts_with("#["))?;
    let within = start == i || past_attributes(code, start).is_none_or(|(j, _)| j > i);
    within.then_some(start)
}

// The type whose fields or variants hold line `i`: of the blocks open there, the innermost opened on a type's own line.
fn holder(source: &Source, i: usize) -> Option<Name> {
    let mut closed = 0usize;
    for j in (0..i).rev() {
        for c in source.code[j].chars().rev() {
            match c {
                '}' | ')' | ']' => closed += 1,
                '{' | '(' | '[' if closed > 0 => closed -= 1,
                '{' | '(' | '[' if HOLDER.is_match(&source.code[j]).unwrap_or(false) => {
                    return name_at(source, j, 0);
                }
                _ => {}
            }
        }
    }
    None
}

// The one item the macro's block opening on line `j` from byte `from` on declares; none where it declares several, or is no block.
fn block_s_item(source: &Source, j: usize, from: usize) -> Option<Name> {
    if !BLOCK.is_match(&source.code[j][from..]).unwrap_or(false) {
        return None;
    }
    let end = fn_end(&source.code, j, from);
    let mut items = (j + 1..=end).filter_map(|k| name_at(source, k, 0));
    items.next().filter(|_| items.next().is_none())
}

// The name a changed line `i` of `source` changes, `said` that line with its comments alone blanked: its function's, the item's it lies
// in, or for an attribute the item below it, else the type holding the field below it or the one item of the macro's block below it;
// `Ok(None)` for a line no test can see past the compile; `Err` for a line no rule names.
pub(super) fn changed_name(source: &Source, i: usize, said: &str) -> Result<Option<Name>, ()> {
    let code = &source.code[i];
    if said.trim().is_empty() {
        return Ok(None);
    }
    if let Some(func) = source.owner(i) {
        let kind = Kind {
            public: public(source, func.start),
            func: true,
            selfless: false,
        };
        return Ok(Some((func.name.clone(), kind, func.module.clone())));
    }
    let attribute = code.trim_start().starts_with("#[");
    // a string's own line, of which the blanking leaves no word (`"a",` of a table)
    let text = said != code && !code.contains(ident);
    if INERT.is_match(code).unwrap_or(false) && !attribute && !text {
        return Ok(None);
    }
    if in_use(&source.code, i) {
        return Ok(None);
    }
    if let Some(start) = attribute_of(&source.code, i) {
        let (j, from) = past_attributes(&source.code, start).ok_or(())?;
        if USE.is_match(&source.code[j][from..]).unwrap_or(false) {
            return Ok(None);
        }
        let named = name_at(source, j, from)
            .or_else(|| holder(source, start))
            .or_else(|| block_s_item(source, j, from));
        return named.map(Some).ok_or(());
    }
    // the item a line lies in: named on the line, or on the nearest line above before a closing brace at the line's start
    for j in (0..=i).rev() {
        if let Some(named) = name_at(source, j, 0) {
            // an item ended on its own line holds no line below it, so a macro's call under a `mod x;` is not named `x`
            let ended = j < i && source.code[j].trim_end().ends_with(';');
            return if ended { Err(()) } else { Ok(Some(named)) };
        }
        if j < i && source.code[j].starts_with('}') {
            break;
        }
    }
    Err(())
}
