// The report told with other words than the built-in ones.

use super::super::text;
use super::*;

// The words of the file `text` in capitals: its keys, its `{figures}` and the mark `look` as they were.
fn louder(text: &str) -> String {
    let word = |quoted: &str| -> String {
        let mut inside = false;
        let each = quoted.chars().map(|c| {
            inside = c == '{' || inside && c != '}';
            if inside {
                c
            } else {
                c.to_ascii_uppercase()
            }
        });
        each.collect()
    };
    let line = |l: &str| match l.split_once(" = ") {
        Some((key, words)) if !l.starts_with('#') => {
            format!("{key} = {}\n", word(words).replace("\"LOOK\"", "\"look\""))
        }
        _ => format!("{l}\n"),
    };
    text.lines().map(line).collect()
}

// Found by the plan review of S3355. Catches a line of the report that is left out, joined or worded by the text of a word and not by its key, so
// that rewording the file changes more than what is read.
// Asserts REPORT_TO_GM_READS_ALONE.reworded_without_build.
#[test]
fn a_report_in_other_words_says_the_same() {
    same_in_other_words(&known());
}

// Asserts REPORT_TO_GM_READS_ALONE.reworded_without_build.
#[test]
fn a_report_of_two_builders_in_other_words_says_the_same() {
    same_in_other_words(&two_builders());
}

fn same_in_other_words(w: &World) {
    let told = || {
        let got = w.made(&some_sizes);
        let marked = got.full.unwrap();
        let form = |full| text::form(&marked, "p", ("", full)).unwrap();
        [
            got.lines + &got.short,
            whole::shown(&marked),
            form(false),
            form(true),
        ]
    };
    let before = told();
    let words = louder(include_str!("../built_in/words.toml"));
    put_in(&w.dir.join("root"), ".settings/ttt/words.toml", &words);
    let after = told();
    for (before, after) in before.iter().zip(&after) {
        assert_ne!(before, after);
        // a list by the alphabet stands by its new words
        let lines = |text: &str| {
            let mut each: Vec<String> = text.lines().map(str::to_lowercase).collect();
            each.sort();
            each
        };
        for (b, a) in lines(before).iter().zip(&lines(after)) {
            assert_eq!(b, a);
        }
        assert_eq!(before.lines().count(), after.lines().count());
    }
}
