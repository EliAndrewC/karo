// HOW LONG A TASK'S TITLE AND DESCRIPTION MAY BE, AND WHAT A TITLE HOLDS: what `make task-add` refuses ([`faults`]), and the words that a
// program files put into that form ([`titled`], [`described`], [`parted`]), since it has nobody to read a refusal and its filing would be lost.
//
// A title has no colon: GitHub reads a task's header as YAML, where `: ` in a value is an error it shows at the head of the page.
// PROCESS: TASK_IS_ITS_OWN_FILE.form_refused

// The most characters of a title (a GUESS).
// PROCESS: TASK_IS_ITS_OWN_FILE.three_parts
pub const TITLE: usize = 120;
// The most characters of a description (a GUESS).
// PROCESS: TASK_IS_ITS_OWN_FILE.three_parts
pub const DESCRIPTION: usize = 800;

// What stands for the words cut off.
const CUT: &str = "...";

// What is wrong with a task's `title` and `description`, each with what mends it; none where both are in form.
#[must_use]
pub fn faults(title: &str, description: &str) -> Vec<String> {
    let mut found = Vec::new();
    let long = title.chars().count();
    if long > TITLE {
        found.push(format!("the title has {long} characters, {TITLE} at most: say in TITLE= what it is, to about 80, and move the rest to DESCRIPTION= (enough to understand it and to know a duplicate) and DETAILS= (paths, figures, causes)"));
    }
    if title.contains(':') {
        found.push("the title holds a colon, which GitHub shows as an error at the head of the task's page: write a dash, a comma or two sentences".to_owned());
    }
    let long = description.chars().count();
    if long == 0 {
        found.push("it has no description: give DESCRIPTION=, enough to understand the task and to know a duplicate".to_owned());
    } else if long > DESCRIPTION {
        found.push(format!("the description has {long} characters, {DESCRIPTION} at most: move what only its builder needs from DESCRIPTION= to DETAILS="));
    }
    found
}

// `words` on one line, cut after a whole word so that at most `most` characters are left.
fn cut(words: &str, most: usize) -> String {
    let line = words.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= most {
        return line;
    }
    let kept: String = line.chars().take(most - CUT.len()).collect();
    // a last word is cut in two only where it is most of the line
    let end = kept.rfind(' ').filter(|at| *at > most / 2);
    let whole = end.map_or(kept.as_str(), |at| &kept[..at]);
    let whole = whole.trim_end_matches(|c: char| !c.is_alphanumeric() && !")`'\"".contains(c));
    format!("{whole}{CUT}")
}

// `words` as a program's title: no colon (`a: b` is `a - b`, `a::b` is `a.b`), and cut to length.
#[must_use]
pub fn titled(words: &str) -> String {
    let words = words.replace("::", ".").replace(": ", " - ");
    cut(words.replace(':', ".").trim(), TITLE)
}

// `words` as a program's description, cut to length: what is cut stands in the text of its task.
#[must_use]
pub fn described(words: &str) -> String {
    cut(words, DESCRIPTION)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Would catch a limit counted in bytes or one off, and a fault told without its mend.
    // Asserts TASK_IS_ITS_OWN_FILE.form_refused.
    #[test]
    fn a_title_and_a_description_are_held_to_their_form() {
        let e = |n: usize| "\u{e9}".repeat(n);
        assert_eq!(faults(&e(TITLE), &e(DESCRIPTION)), [""; 0]);
        let found = faults(&format!("a: {}", e(TITLE)), "");
        let said = ["has 123 characters", "holds a colon", "no description"];
        assert_eq!(found.len(), 3);
        for (why, words) in found.iter().zip(said) {
            assert!(why.contains(words), "{why}");
        }
        let found = faults("a", &e(DESCRIPTION + 1));
        assert!(found[0].contains("801 characters, 800 at most"));
    }

    // Would catch a program's filing that its own words would have refused.
    // Asserts TASK_IS_ITS_OWN_FILE.form_refused.
    #[test]
    fn a_program_s_words_are_put_into_form() {
        assert_eq!(
            titled("a: b::c at 05:00,\n and d"),
            "a - b.c at 05.00, and d"
        );
        let long = format!("{}, then: more", "word ".repeat(40));
        let title = titled(&long);
        assert!(title.ends_with(" word...") && title.chars().count() <= TITLE);
        assert_eq!(faults(&title, &described(&long.repeat(9))), [""; 0]);
        let one = "\u{e9}".repeat(200);
        assert_eq!(titled(&one).chars().count(), TITLE);
        assert_eq!(titled("a:b"), "a.b");
    }
}
