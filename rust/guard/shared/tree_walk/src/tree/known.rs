// What the walk knows of a place it cannot resolve, and where such a write is taken to land.

use super::class::{class_under, classify};
use super::env::{resolve, substituted, Env};
use super::quoted::strip_quote_chars;

// What the walk knows of a place it cannot resolve, for `settled`; a resolved place carries `Shell`, which is never read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Known {
    // Its word is whole and relative: only where the shell stands is unknown (after a `cd` the walk cannot read).
    Shell,
    // The start of it, absolute, up to the first part the walk cannot read: `$R/out.$n` with `R=/tmp/r` is `/tmp/r/out.`.
    Under(String),
    // Nothing: its word begins with what the walk cannot read (`$X/b`, a loop's variable, `$(dirname $F)`).
    Nothing,
}

// What the walk knows of a write word it cannot resolve: its part before the first variable the command does not set, a relative
// one resolved where the shell stands.
pub(super) fn known_place(token: &str, env: &Env, home: &str, eff: Option<&str>) -> Known {
    let word = substituted(strip_quote_chars(token), env, home);
    let Some(cut) = word.find(['$', '`']) else {
        return Known::Shell;
    };
    let literal = &word[..cut];
    if literal.is_empty() {
        return Known::Nothing;
    }
    let (dir, partial) = literal.rsplit_once('/').map_or((".", literal), |(d, p)| {
        (if d.is_empty() { "/" } else { d }, p)
    });
    match resolve(dir, env, home, eff) {
        Some(d) if d == "/" => Known::Under(format!("/{partial}")),
        Some(d) => Known::Under(format!("{d}/{partial}")),
        None => Known::Shell,
    }
}

// The one rule for a place the walk cannot resolve, the same for every tool, a redirect's, a `cp`'s and a git form's alike: what the
// walk knows of it decides. A place it knows the start of lies where that start does. One it knows nothing of - a word led by a
// substitution it cannot run, a name read from input, a start the mirror lies under (`/$X`) - is the mirror's where the shell was last
// known to be in the mirror, and elsewhere otherwise, in a clone too. Read as never the mirror's, it would be a way past the guards:
// `cd $(somewhere) && git commit`, or `R=$(git rev-parse --show-toplevel); echo x > $R/f` standing in the mirror. What can be read
// from the text is resolved before this rule is needed (`bind`: a loop's values, a name no one assigns read as empty, `$(dirname X)`).
// PROCESS: SESSION_WRITES_IN_OWN_TREE.unknown_last_known
pub(super) fn settled(
    path: Option<&str>,
    known: &Known,
    hint: &'static str,
    main: &str,
) -> &'static str {
    let last_known = if hint == "main" { "main" } else { "elsewhere" };
    match (classify(path, main), known) {
        ("unknown", Known::Under(start)) => class_under(start, main).unwrap_or(last_known),
        ("unknown", _) => last_known,
        (class, _) => class,
    }
}

// The start of a write the walk cannot place, absolute, up to the first part it cannot read, dots standing for the rest:
// `/tmp/f-...`. None for a placed write, and where nothing is known of the word or only its `/`.
pub(super) fn begins(path: Option<&str>, known: &Known) -> Option<String> {
    match (path, known) {
        (None, Known::Under(start)) if start != "/" => Some(format!("{start}...")),
        _ => None,
    }
}

// Where a `cd` leaves the shell, for the hint: the class of the place it resolves to, else of the start the walk knows, or None where
// nothing is known, which leaves the hint where the shell was last known.
pub(super) fn cd_class(
    eff: Option<&str>,
    known: Option<Known>,
    main: &str,
) -> Option<&'static str> {
    match (eff, known) {
        (Some(_), _) => Some(classify(eff, main)),
        (None, Some(Known::Under(start))) => class_under(&start, main),
        _ => None,
    }
}
