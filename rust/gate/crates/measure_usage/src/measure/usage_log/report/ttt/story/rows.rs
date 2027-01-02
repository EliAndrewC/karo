// THE ROWS OF ONE WINDOW: each piece of it laid to its row, a gap's by what the command ran beside its `make` or between two steps.

use std::cell::OnceCell;
use std::fmt::Display;

use super::super::super::super::super::events::fixed;
use super::super::super::super::read::Call;
use super::super::calls::{
    after_make, beside_make, by_program, changes_files, on_page, targets, Asked, Scripts,
};
use super::super::names::{self, Helps};
use super::super::overlap::OVERLAP;
use super::super::sides::{clocked, Side};
use super::super::steps::Step;
use super::super::words::{put, said as word};
use super::super::{short, why};
use super::stretch::AT;
use super::{Piece, Rows, Stretch};

// The row of what a command ran before its `make` or after it, and the words for it.
pub(super) fn beside_row(
    own: &[&Step],
    main: &[&Call],
    (words, whys): ((&Scripts, &Helps), &Whys),
    of: &dyn Fn(&Call) -> Asked,
    out: &mut Stretch,
) -> Option<(String, String)> {
    let script = |c: &Call| !own.is_empty() && (of(c).any() || of(c).unread);
    let beside = main
        .iter()
        .filter(|c| !targets(&c.command).is_empty() || script(c));
    let mut beside = beside.filter_map(|c| {
        // the row is of what stood beside alone, and not of the `make`
        let own = Call {
            command: beside_make(&c.command)?,
            ..(*c).clone()
        };
        let edits = changes_files(&own.command);
        let why = if edits {
            word("purposes", "by-command").to_owned()
        } else {
            why::why(&own, words)
        };
        let command = by_program(&own).then_some(c.command.as_str());
        Some((on_page(&own, &why), whys.of(c).to_owned(), command))
    });
    beside.next_back().map(|(row, ran, command)| {
        if let Some(command) = command {
            out.hold(&row, command);
        }
        (row, ran)
    })
}

// What the rows of the window's pieces are named from.
pub(super) struct Around<'a> {
    // the makes that each of `main` asks, and what all of them are called: found once for the window, each of whose gaps wants both (S3613)
    pub(super) asked: Vec<Vec<String>>,
    pub(super) called: OnceCell<String>,
    pub(super) told_as: &'a [Piece<'a>],
    pub(super) own: &'a [&'a Step],
    pub(super) main: &'a [&'a Call],
    pub(super) beside: Option<(String, String)>,
    pub(super) edited: bool,
    pub(super) words: (&'a Scripts<'a>, &'a Helps),
    pub(super) whys: &'a Whys<'a>,
}

// What each call of a window was for, each found once: its rows, its name and the words of its step all ask it (S3653).
pub(super) struct Whys<'a> {
    words: (&'a Scripts<'a>, &'a Helps),
    each: Vec<(&'a Call, OnceCell<String>)>,
}

impl<'a> Whys<'a> {
    pub(super) fn new(calls: &'a [Call], words: (&'a Scripts<'a>, &'a Helps)) -> Self {
        let each = calls.iter().map(|c| (c, OnceCell::new())).collect();
        Self { words, each }
    }

    // That of `call`, one of the window's own and no copy of one.
    pub(super) fn of(&self, call: &Call) -> &str {
        let held = self.each.iter().find(|(c, _)| std::ptr::eq(*c, call));
        held.map_or("", |(c, said)| said.get_or_init(|| why::why(c, self.words)))
    }
}

// A row of a gap: its name, the words said of it, and whether it is a gap no name was found for.
pub(super) struct Gap {
    row: String,
    said: Option<String>,
    unknown: Option<bool>,
}

impl Around<'_> {
    // what the commands of a call that stand after its last `make` are called, of a gap from `from` to `to` that they filled
    fn after(&self, from: f64, to: f64) -> Option<String> {
        let filled = self.main.iter().zip(&self.asked).filter(|(c, asked)| {
            let mut its = self
                .own
                .iter()
                .filter(|s| asked.contains(&s.make))
                .peekable();
            let ended = its.peek().is_some() && its.all(|s| s.span.1 <= from + OVERLAP);
            ended && c.t1.is_some_and(|end| end >= f64::midpoint(from, to))
        });
        let mut each: Vec<String> = filled.flat_map(|(c, _)| after_make(&c.command)).collect();
        each.dedup();
        let named: Vec<String> = each.iter().take(3).map(|p| format!("`{p}`")).collect();
        let named = named.join(", ");
        match each.len() {
            0 => None,
            n if n > 3 => {
                let with: [(&str, &dyn Display); 2] = [("names", &named), ("n", &(n - 3))];
                Some(put("commands", "after-make-more", &with))
            }
            _ => Some(put("commands", "after-make", &[("names", &named)])),
        }
    }

    // What the window's commands are called, those side by side as one.
    fn called(&self) -> String {
        let all = self.called.get_or_init(|| {
            let each = self
                .main
                .iter()
                .map(|c| short::called_as(c, self.words.1, || self.whys.of(c).to_owned()));
            let mut each: Vec<String> = each.collect();
            each.sort();
            each.dedup();
            each.join(word("joins", "both"))
        });
        all.clone()
    }

    // Each piece laid to its row, from `began`.
    pub(super) fn rows_told(&self, began: f64, out: &mut Stretch) {
        let told_as = self.told_as;
        let mut began = began;
        for (i, (row, secs, ..)) in told_as.iter().enumerate() {
            let from = began;
            began += secs;
            let gap = match row {
                Some(row) => Gap {
                    row: row.clone(),
                    said: None,
                    unknown: None,
                },
                None => self.gap(i, from, *secs, out),
            };
            if let Some(unknown) = gap.unknown {
                out.unnamed += secs;
                out.unknown += if unknown { *secs } else { 0.0 };
            }
            if let Some(said) = gap.said {
                out.plain.insert(gap.row.clone(), said);
            }
            *out.rows.entry(gap.row).or_default() += secs;
        }
    }

    // The row of a gap of `secs` that stands between no named pieces: its own commands, laid side by side where they are several.
    fn both(&self, secs: f64, out: &mut Stretch) -> String {
        let named = |c: &Call| on_page(c, self.whys.of(c));
        let mut each: Vec<String> = self.main.iter().map(|c| named(c)).collect();
        each.sort();
        each.dedup();
        let row = each.join(word("joins", "beside"));
        if each.len() > 1 {
            let span = |c: &Call| (c.t0, c.t1.unwrap_or(c.t0));
            let [each, added] = clocked(self.main.iter().map(|c| (named(c), span(c))));
            out.sides.push(Side {
                secs,
                each,
                added,
                rows: Rows::from([(row.clone(), secs)]),
                ..Side::default()
            });
        }
        row
    }

    // The row of the gap that is piece `i`, of `secs` from `from`.
    fn gap(&self, i: usize, from: f64, secs: f64, out: &mut Stretch) -> Gap {
        let (told_as, beside) = (self.told_as, &self.beside);
        let side = |at: Option<usize>| at.and_then(|n| told_as.get(n)).and_then(|t| t.0.clone());
        let make = |at: Option<usize>| at.and_then(|n| told_as.get(n)).map(|t| t.2);
        // nothing of one run stands between two others' steps, nor between two runs of one `make`
        let apart = make(i.checked_sub(1)) != make(Some(i + 1))
            || i > 0
                && told_as
                    .get(i + 1)
                    .is_some_and(|next| names::two_runs(told_as[i - 1].3[1], next.3[0]));
        let mut gap = None;
        let mut said;
        let row = 'row: {
            said = Some(self.called());
            let saved = if self.edited {
                word("commands", "saving-starting")
            } else {
                names::starting()
            };
            let last = side(i.checked_sub(1));
            let follow = || self.after(from, from + secs);
            if let Some(row) = last.filter(|_| beside.is_none()).and_then(|_| follow()) {
                said = None;
                break 'row row;
            }
            match (side(i.checked_sub(1)), side(Some(i + 1))) {
                (None, None) if beside.is_some() => {
                    let (row, ran) = beside.clone().unwrap_or_default();
                    said = Some(ran);
                    row
                }
                (None, None) => self.both(secs, out),
                (None, _) | (_, None) if beside.is_some() => {
                    let (row, ran) = beside.clone().unwrap_or_default();
                    out.apart.push((ran.clone(), secs, i == 0));
                    said = Some(ran);
                    row
                }
                (Some(_), Some(_)) if apart && beside.is_some() => {
                    let (row, ran) = beside.clone().unwrap_or_default();
                    said = Some(ran);
                    row
                }
                (last, next) => {
                    let what = match (last, next) {
                        (None, _) => Some(saved),
                        (_, None) => Some(word("commands", "output")),
                        // no step of one run leads to another's
                        _ if apart => None,
                        _ => names::gap(told_as[i - 1].3[1], told_as[i + 1].3[0]),
                    };
                    let what = what.filter(|_| secs <= names::GAP_S);
                    gap = Some(what.is_none());
                    // to the thousandth of a second, as the log's own times are
                    let unknown =
                        || format!("{}{AT}{}", word("commands", "unknown"), fixed(from, 3));
                    what.map_or_else(unknown, str::to_owned)
                }
            }
        };
        Gap {
            row,
            said,
            unknown: gap,
        }
    }
}
