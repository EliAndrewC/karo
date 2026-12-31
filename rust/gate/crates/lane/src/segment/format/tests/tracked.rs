// The tracked file, `.settings/status-line.jinja`, that the GM reads the status line by: this test alone reads it. The file is edited by
// hand and with no build, so nothing here holds a word of it or an order (S3363). What the code owes any template is tested beside this, on
// templates of the tests' own.

use super::super::faults;
use super::FILE;

// It reads, every field is one this build names, and it prints in every state with no error. A misspelt field would show as nothing in the
// line, so it has to be red here.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.words_in_template.
#[test]
fn the_tracked_format_reads() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let text = std::fs::read_to_string(root.join(FILE)).unwrap();
    assert_eq!(faults(&text), Vec::<String>::new());
}
