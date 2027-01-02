// What a plan review reads.

use std::path::Path;

use fancy_regex::Captures;
use serde_json::{json, Value};

use super::super::tests::{git, repo};
use super::{
    build, delta_prompt, expand_ranges, measured, opens_id, paragraphs, request_sections,
    requirements, spec_amendments, task_prompt, trimmed_request, AIMED, DECISION, IDS, NAMED,
    QUALIFIED, WHERE,
};
use crate::checks::scratch;

const REQUEST: &str = "# Feature 900 - the GM's request\n\n> the original words\n\n## Amendment 1 (2026-10-01)\n\nThe first change.\n\n> one\n\n### Amendment 1, extended\n\n> one more\n\n## Amendment 2 (2026-10-02)\n\nThe second change.\n\n> two\n\n## Amendment 3 (2026-10-03)\n\n> three\n";
const SPEC: &str = "## Requirements\n\n- **FR-001 The original.** x\n\n### Amendment 1 - first (`request.md`, Amendment 1)\n\n- **FR-002 One.** y\n\n### Amendment 2 - second\n\n- **FR-003 Two.** z\n- **SC-009** (FR-003) measured\n\n## Success criteria\n";

// The amendment the blocks answer on a spec of one file.
fn answered(under: &[(String, String)], spec: &str) -> Option<u32> {
    super::answered(under, &[spec.to_owned()])
}

fn under(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(k, b)| ((*k).to_owned(), (*b).to_owned()))
        .collect()
}

#[test]
fn the_newest_amendment_carries_the_original_and_itself() {
    let n = answered(
        &under(&[(
            "## Amendment 3 (FR-004)",
            "## Amendment 3 (FR-004)\n\n**D9 - x.**",
        )]),
        SPEC,
    );
    let (req, index) = trimmed_request(REQUEST, n);
    assert_eq!(n, Some(3));
    assert!(
        req.contains("> the original words")
            && req.contains("> three")
            && !req.contains("> one")
            && !req.contains("> two")
    );
    assert!(
        index.contains("## Amendment 1 (2026-10-01) - The first change.")
            && index.contains("## Amendment 2 (2026-10-02) - The second change.")
    );
}

#[test]
fn an_earlier_amendment_carries_every_later_one() {
    let n = answered(
        &under(&[("plan block", "**D4 - the wave (FR-003, SC-009).** text")]),
        SPEC,
    );
    let (req, index) = trimmed_request(REQUEST, n);
    assert_eq!(n, Some(2));
    assert!(req.contains("> two") && req.contains("> three") && !req.contains("> one"));
    assert!(!req.contains("### Amendment 1, extended"));
    assert_eq!(index.matches("## Amendment").count(), 1);
}

#[test]
fn a_later_amendment_correcting_an_earlier_requirement_carries_the_earlier_words() {
    let n = answered(
        &under(&[(
            "## Amendment 3, reopened (FR-002 corrected)",
            "## Amendment 3, reopened (FR-002 corrected)\n\n**D9 - x.**",
        )]),
        SPEC,
    );
    let (req, index) = trimmed_request(REQUEST, n);
    assert_eq!(n, Some(1));
    assert!(req.contains("> one") && req.contains("> three") && index.is_empty());
}

#[test]
fn the_earliest_of_several_blocks_wins_and_an_original_block_gets_it_whole() {
    let n = answered(
        &under(&[("## Amendment 3", "x"), ("## Amendment 1, reopened", "y")]),
        SPEC,
    );
    assert_eq!(n, Some(1));
    assert!(trimmed_request(REQUEST, n).0.contains("> one more"));
    assert_eq!(
        answered(
            &under(&[("## Decisions", "**D1 - the original (FR-001).**")]),
            SPEC
        ),
        None
    );
    assert_eq!(
        answered(
            &under(&[("## Amendment 2", "x"), ("## Phases", "nothing cited")]),
            SPEC
        ),
        None
    );
    assert_eq!(
        answered(&under(&[("key", "## Amendment 2\n")]), SPEC),
        Some(2)
    );
    assert_eq!(answered(&[], SPEC), None);
    assert_eq!(
        trimmed_request(REQUEST, None),
        (REQUEST.to_owned(), String::new())
    );
    let plain = "# Feature 901\n\n> just the words\n";
    assert_eq!(
        trimmed_request(plain, Some(2)),
        (plain.to_owned(), String::new())
    );
    assert_eq!(request_sections(plain), (plain, Vec::new()));
}

const PLAN: &str = "# Plan\n\n**D1 - shared.** Every gate is checked once.\n\n## Batch 2\n\n### Wave 2 (T02)\n\n**D3 - the well.** The well stands by the lane (FR-002).\n\n## Notes\n\nA note.\n";
const SPEC2: &str = "# Spec\n\n## Requirements\n\n- **FR-001 The sty.** A sty stands against the house.\n- **FR-002 The well.** A well stands by its lane.\n- **FR-003 Unrelated.** Something else entirely.\n\n## Success criteria\n\n- **SC-001** (FR-001) The sty is drawn.\n";

fn feature() -> (karo_os::tempdir::TempDir, std::path::PathBuf) {
    let root = repo();
    let dir = root.join("specs/open/features/999-x");
    std::fs::create_dir_all(&dir).unwrap();
    for (name, text) in [
        ("plan.md", PLAN),
        ("spec.md", SPEC2),
        ("request.md", "> the GM's words\n"),
    ] {
        std::fs::write(dir.join(name), text).unwrap();
    }
    (root, dir)
}

fn read(dir: &Path, name: &str) -> String {
    std::fs::read_to_string(dir.join(name)).unwrap()
}

#[test]
fn a_requirement_cited_as_another_feature_s_is_bundled_from_that_feature() {
    let (root, dir) = feature();
    let other = root.join("specs/open/features/375-enforced");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(other.join("spec.md"), "## Requirements\n\n- **FR-002 The archive.** Archiving voids nothing.\n- **FR-044 The plan.** Finished sections move.\n").unwrap();
    let out = scratch("out");
    let body = "## T05 - x\n\nAs feature 375's FR-002 has it, and 375 FR-044, and feature 375, FR-099 (no such id); FR-001 is ours; feature 999 FR-003 too; feature 123 FR-001 nowhere.\n";
    let m = build(&dir, &out, "t", &under(&[("## T05 - x", body)]), &[], "how").unwrap();
    let cited = read(m.parent().unwrap(), "spec-cited.md");
    assert!(
        cited.contains("<!-- feature 375 -->\n- **FR-002 The archive.**")
            && cited.contains("FR-044 The plan.")
    );
    assert!(
        cited.contains("FR-001 The sty.")
            && cited.contains("FR-003 Unrelated")
            && !cited.contains("FR-002 The well.")
    );
    // an id not where it is named is named as not found, never dropped without a word
    assert!(cited.contains(
        "<!-- feature 375 -->\n- **FR-099**: NOT FOUND - feature 375-enforced holds no FR-099"
    ));
    assert!(cited
        .contains("<!-- feature 123 -->\n- **FR-001**: NOT FOUND - no feature 123 in this tree"));
    std::fs::write(
        other.join("plan.md"),
        "# Plan\n\n**D18 - lands open.** An open box holds the landing unless the line names it.\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("plan.md"),
        format!("{PLAN}\n**D18 - the sty.** One predicate.\n"),
    )
    .unwrap();
    for body in [
        "## T05 - x\n\nFeature 375 plan D18 says so.\n",
        "## T05 - x\n\nFeature 375 amendment 11 (D18) holds; 375 amendment 6, FR-002 too.\n",
    ] {
        let m = build(
            &dir,
            &out,
            "t2",
            &under(&[("## T05 - x", body)]),
            &[],
            "how",
        )
        .unwrap();
        let cited = read(m.parent().unwrap(), "spec-cited.md");
        assert!(cited.contains("D18 - lands open.") && !cited.contains("D18 - the sty."));
    }
}

#[test]
fn the_bundle_is_lean_and_shows_each_earlier_verdict() {
    let (_dir, dir) = feature();
    let out = scratch("out");
    let earlier = [
        ("T05".to_owned(), "then".to_owned(), "BLOCKED".to_owned()),
        ("T06".to_owned(), "before".to_owned(), String::new()),
    ];
    let m = build(
        &dir,
        &out,
        "T05",
        &under(&[("the section of T05", "now D3 and FR-002")]),
        &earlier,
        "how to record",
    )
    .unwrap();
    let b = m.parent().unwrap();
    let text = read(b, "earlier.md");
    assert!(text.starts_with("# Each changed block's text when last judged, with that verdict"));
    assert!(
        text.contains("<!-- block \"T05\" verdict BLOCKED -->\nthen")
            && text.contains("\"T06\" verdict no verdict recorded")
            && !text.contains("CLEAR")
    );
    assert!(
        read(b, "MANIFEST.md").contains("and the verdict it got")
            && read(b, "MANIFEST.md").contains("how to record")
    );
    assert_eq!(read(b, "request.md"), "> the GM's words\n");
    assert!(read(b, "request-index.md").contains("(none - the whole request"));
    assert!(read(b, "spec-cited.md").contains("FR-002 The well."));
    assert!(read(b, "spec-index.md").contains("FR-003 Unrelated"));
    assert!(read(b, "blocks.md").contains("<!-- block \"the section of T05\" sha256 "));
    // the rulings the blocks cite ride in their own file, which the MANIFEST names
    assert!(read(b, "rulings.md").ends_with("(none - the blocks cite no `ask:` ruling)\n"));
    assert!(read(b, "MANIFEST.md")
        .contains("`rulings.md` the round arbiter's ruling, why, what and tooling fix"));
    let none = build(&dir, &out, "T06", &under(&[("T06", "x")]), &[], "h").unwrap();
    assert!(read(none.parent().unwrap(), "earlier.md").contains("every block here is new"));
}

// A reviewer copies a block's key from its comment into `make plan-verdict BLOCKS=1`, so the comment carries the heading as plan.md holds
// it - a double quote and a non-ASCII letter unescaped, or the record would be refused.
#[test]
fn a_block_s_key_comment_is_the_heading_as_plan_md_holds_it() {
    let (_dir, dir) = feature();
    let out = scratch("out-key");
    let key = "### T32 (`make rust-test CRATE=\"<several>\"` failed, caf\u{e9})";
    let earlier = [(key.to_owned(), "then".to_owned(), "BLOCKED".to_owned())];
    let m = build(&dir, &out, "k", &under(&[(key, "body")]), &earlier, "h").unwrap();
    let b = m.parent().unwrap();
    let blocks = read(b, "blocks.md");
    let copied = blocks
        .strip_prefix("<!-- block \"")
        .and_then(|rest| rest.split_once("\" sha256 "))
        .map(|(k, _)| k);
    assert_eq!(copied, Some(key));
    let (was, want) = (
        read(b, "earlier.md"),
        format!("<!-- block \"{key}\" verdict BLOCKED -->\nthen"),
    );
    assert!(was.contains(&want));
}

#[test]
fn a_feature_with_no_request_gets_no_bundle_and_a_long_name_is_cut() {
    let root = scratch("no-request");
    let dir = root.join("specs/open/features/905-x");
    std::fs::create_dir_all(&dir).unwrap();
    let out = scratch("out");
    let why = build(&dir, &out, "T01", &under(&[("T01", "x")]), &[], "h").unwrap_err();
    assert!(why.contains("feature 905-x's request.md is missing") && why.contains("verbatim"));
    assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0);
    let (_dir, dir) = feature();
    let long = "x".repeat(200);
    let m = build(&dir, &out, &long, &under(&[("T01", "y")]), &[], "h").unwrap();
    assert!(m.parent().unwrap().file_name().unwrap().len() < 150);
}

#[test]
fn a_block_key_in_a_comment_is_escaped_as_json_escapes_it() {
    assert_eq!(
        super::ascii_json("a é \"b\" 𝄞"),
        "\"a \\u00e9 \\\"b\\\" \\ud834\\udd1e\""
    );
}

fn record_review(dir: &Path, review: &Value) {
    karo_records::features::testkit::review(dir, review.to_string());
}

#[test]
fn a_task_prompt_shows_the_section_s_earlier_text() {
    let (root, dir) = feature();
    let out = scratch("out");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "c"]);
    let sec = super::super::sections::task_sections(PLAN)["T02"].clone();
    let sha = super::super::sections::digest(sec.as_bytes());
    record_review(
        &dir,
        &json!({"tasks": {"T02": {"section_sha256": sha, "verdict": "BLOCKED"}}}),
    );
    std::fs::write(dir.join("plan.md"), PLAN.replace("the lane", "the road")).unwrap();
    let prompt = task_prompt(&dir, &out, "T02", false).unwrap();
    assert!(prompt.contains("feature 999-x, task T02"));
    let b = bundle_of(&prompt);
    assert!(
        read(&b, "earlier.md").contains("verdict BLOCKED")
            && read(&b, "MANIFEST.md").contains("TASK=T02")
    );
    // the tree it was built from is named, and the recording command runs there
    let tree = std::fs::canonicalize(&root).unwrap().display().to_string();
    let manifest = read(&b, "MANIFEST.md");
    assert!(manifest.contains(&format!("Built from the tree `{tree}`")));
    // would catch: a reviewer left to search the disk for the tool, a log or a task's notes
    assert!(manifest.contains("There `make where T=<task>`"));
    assert!(manifest.contains(&format!("make -C {tree} plan-verdict F=999 TASK=T02 FILE=")));
}

#[test]
fn a_delta_prompt_carries_earlier_text_and_removed_blocks_and_each_block_set_its_own_directory() {
    let (root, dir) = feature();
    let out = scratch("out");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "c"]);
    let notes = "## Notes\n\nA note.\n";
    let gone = "## Gone\n\nold text\n";
    let review = json!({"blocks": {"### Wave 2 (T02)": {"sha256": "x", "verdict": "CLEAR", "text": "was"}, "## Notes": {"sha256": super::block_digest(notes), "verdict": "BLOCKED"}, "## Gone": {"sha256": super::block_digest(gone), "verdict": "CLEAR", "text": gone}}});
    record_review(&dir, &review);
    let keys = [
        "### Wave 2 (T02)".to_owned(),
        "## Notes".to_owned(),
        "(removed) ## Gone".to_owned(),
        "(removed) ## Never".to_owned(),
    ];
    let prompt = delta_prompt(&dir, &out, &keys).unwrap();
    assert!(prompt.contains("MODE 4: PLAN REVIEW of 4 changed block(s)"));
    let manifest = prompt
        .split("read ")
        .nth(1)
        .unwrap()
        .split(" and the files")
        .next()
        .unwrap()
        .to_owned();
    let b = Path::new(&manifest).parent().unwrap().to_owned();
    assert!(b
        .file_name()
        .unwrap()
        .to_string_lossy()
        .starts_with("plan-999-x-blocks-plan-"));
    let earlier = read(&b, "earlier.md");
    assert!(
        earlier.contains("verdict CLEAR -->\nwas")
            && earlier.contains("(removed) ## Gone")
            && earlier.contains("verdict BLOCKED -->\n## Notes")
    );
    assert!(
        read(&b, "MANIFEST.md").contains("BLOCKS=1")
            && read(&b, "MANIFEST.md").contains("\"(removed) ## Gone\": \"removed\"")
    );
    let tree = std::fs::canonicalize(&root).unwrap().display().to_string();
    assert!(read(&b, "MANIFEST.md")
        .contains(&format!("make -C {tree} plan-verdict F=999 BLOCKS=1 FILE=")));
    let plain = delta_prompt(&dir, &out, &["## Notes".to_owned()]).unwrap();
    assert!(plain.contains("blocks-plan-"));
    std::fs::write(dir.join("plan.md"), format!("{PLAN}\n### T02 extra\n\nz\n")).unwrap();
    assert!(delta_prompt(&dir, &out, &["### T02 extra".to_owned()])
        .unwrap()
        .contains("blocks-T02-"));
}

#[test]
fn the_request_is_trimmed_to_the_amendment_the_blocks_answer() {
    let (_dir, dir) = feature();
    std::fs::write(dir.join("request.md"), REQUEST).unwrap();
    let out = scratch("out");
    let m = build(
        &dir,
        &out,
        "t",
        &under(&[("## Amendment 3", "x")]),
        &[],
        "h",
    )
    .unwrap();
    let b = m.parent().unwrap();
    assert!(read(b, "request-index.md").contains("## Amendment 1 (2026-10-01) - The first change."));
    assert!(!read(b, "request.md").contains("> one"));
}

// The reviewer reads the bundle alone, so the GM's words in a part written by hand ride in its request.md, and no reviewer looks for them
// in the tree (529 T14's three rounds, 2026-12-26).
#[test]
fn the_bundle_holds_the_words_of_a_request_s_part_written_by_hand() {
    let (_dir, dir) = feature();
    std::fs::write(
        dir.join("request.md"),
        "> one\n\nMore in `request/01-a.md`.\n",
    )
    .unwrap();
    std::fs::create_dir_all(dir.join("request")).unwrap();
    std::fs::write(dir.join("request/01-a.md"), "> the words of that day\n").unwrap();
    let out = scratch("out");
    let m = build(&dir, &out, "t", &under(&[("## Notes", "x")]), &[], "h").unwrap();
    let held = read(m.parent().unwrap(), "request.md");
    assert!(held.contains("> one") && held.contains("> the words of that day"));
}

#[test]
fn the_bundle_is_lean_and_each_block_set_has_its_own_directory() {
    let (root, dir) = feature();
    let out = scratch("out");
    let reviewed = json!({"blocks": {"### Wave 2 (T02)": {"sha256": super::block_digest("### Wave 2 (T02)\n\n**D3 - the well.** The well stands by the lane (FR-002).\n\n"), "verdict": "CLEAR"}}});
    record_review(&dir, &reviewed);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "reviewed"]);
    std::fs::write(
        dir.join("plan.md"),
        PLAN.replace(
            "by the lane (FR-002)",
            "by the lane, two to a lane (FR-002)",
        ),
    )
    .unwrap();
    let key = ["### Wave 2 (T02)".to_owned()];
    let prompt = delta_prompt(&dir, &out, &key).unwrap();
    let first = Path::new(
        prompt
            .split("read ")
            .nth(1)
            .unwrap()
            .split(" and the files")
            .next()
            .unwrap(),
    )
    .parent()
    .unwrap()
    .to_owned();
    assert_eq!(read(&first, "request.md"), "> the GM's words\n");
    let cited = read(&first, "spec-cited.md");
    assert!(
        cited.contains("FR-002 The well.** A well stands by its lane.")
            && !cited.contains("FR-003")
    );
    assert!(read(&first, "spec-index.md").contains("FR-003 Unrelated"));
    assert!(
        read(&first, "blocks.md").contains("two to a lane")
            && !read(&first, "blocks.md").contains("Notes")
    );
    assert!(
        read(&first, "earlier.md").contains("by the lane (FR-002)")
            && read(&first, "earlier.md").contains("verdict CLEAR -->")
    );
    let size: u64 = std::fs::read_dir(&first)
        .unwrap()
        .flatten()
        .map(|e| e.metadata().unwrap().len())
        .sum();
    // the MANIFEST names its tree twice, the line and the recording command
    let tree = std::fs::canonicalize(dir.parent().unwrap().parent().unwrap())
        .unwrap()
        .display()
        .to_string()
        .len();
    let told = WHERE.len() + AIMED.len() + super::super::rule_first::alone::mended::ASKED.len();
    assert!(size < (SPEC2.len() + PLAN.len() + told + 2000 + 2 * tree) as u64);
    std::fs::write(
        dir.join("plan.md"),
        PLAN.replace(
            "by the lane (FR-002)",
            "by the lane, three to a lane (FR-002)",
        ),
    )
    .unwrap();
    let again = delta_prompt(&dir, &out, &key).unwrap();
    let second = Path::new(
        again
            .split("read ")
            .nth(1)
            .unwrap()
            .split(" and the files")
            .next()
            .unwrap(),
    )
    .parent()
    .unwrap()
    .to_owned();
    assert_ne!(first, second);
    assert!(read(&first, "blocks.md").contains("two to a lane"));
}

// The bundle directory a dispatch prompt names.
fn bundle_of(prompt: &str) -> std::path::PathBuf {
    let manifest = prompt.split("read ").nth(1).unwrap();
    let manifest = manifest.split(" and the files").next().unwrap();
    Path::new(manifest).parent().unwrap().to_owned()
}

// Two trees, one bundles directory: two worktrees of one feature owe the same changed blocks whenever their plans agree, and a second `make
// plan-delta` must not rewrite the first's bundle - its tree line and recording command the other tree's - under the first's reviewer. So
// the changed-blocks bundle is the tree's, and so is a task's own bundle.
#[test]
fn two_trees_owing_the_same_blocks_get_a_bundle_each_and_one_tree_keeps_its_own() {
    let ((one, dir_one), (two, dir_two)) = (feature(), feature());
    let out = scratch("out");
    let keys = ["## Notes".to_owned()];
    let first = bundle_of(&delta_prompt(&dir_one, &out, &keys).unwrap());
    let second = bundle_of(&delta_prompt(&dir_two, &out, &keys).unwrap());
    assert_ne!(first, second);
    // the first tree's bundle still names the first tree, the second's the second
    for (root, bundle) in [(&one, &first), (&two, &second)] {
        let tree = std::fs::canonicalize(root).unwrap().display().to_string();
        assert!(read(bundle, "MANIFEST.md").contains(&format!("Built from the tree `{tree}`")));
    }
    // one tree's rebuild is the same directory, its name the shape every reader of it matches: `-blocks-<tasks>-<8 hex>`
    assert_eq!(
        bundle_of(&delta_prompt(&dir_one, &out, &keys).unwrap()),
        first
    );
    let name = first.file_name().unwrap().to_string_lossy().into_owned();
    let hex = name.strip_prefix("plan-999-x-blocks-plan-").unwrap();
    let shaped = hex.len() == 8 && hex.chars().all(|c| c.is_ascii_hexdigit());
    assert!(shaped, "{name}");
    // one task decided in two trees, as it can be started in a pool tree and the clone both, gets two bundles too
    let task_one = bundle_of(&task_prompt(&dir_one, &out, "T02", false).unwrap());
    let task_two = bundle_of(&task_prompt(&dir_two, &out, "T02", false).unwrap());
    assert_ne!(task_one, task_two);
    for (root, bundle) in [(&one, &task_one), (&two, &task_two)] {
        let tree = std::fs::canonicalize(root).unwrap().display().to_string();
        assert!(read(bundle, "MANIFEST.md").contains(&format!("Built from the tree `{tree}`")));
    }
    // one tree's re-decide is the same directory, named `plan-<feature>-<task>-<8 hex>` - the shape the plan hold matches
    assert_eq!(
        bundle_of(&task_prompt(&dir_one, &out, "T02", false).unwrap()),
        task_one
    );
    let name = task_one.file_name().unwrap().to_string_lossy().into_owned();
    let hex = name.strip_prefix("plan-999-x-T02-").unwrap();
    assert!(hex.len() == 8 && hex.chars().all(|c| c.is_ascii_hexdigit()));
}

// Catches a line that may hold an id kept from the pattern, and a numbered answer or a word in D, most of the plan's lines, put to it.
#[test]
fn a_line_is_put_to_the_id_patterns_where_an_id_may_open_it() {
    for held in [
        "### D7 - the well",
        "- **D7. The well.**",
        "- D7 - the well",
        "**FR-007** a bath",
        "  - **SC-005a** a bath",
        "- **T306-D2, the drain**",
    ] {
        assert!(opens_id(held), "{held}");
    }
    for held in [
        "1. **Which rule?**",
        "- **Decided**: a well, as T3-D1 says",
        "- **Taken**: a tub",
        "S12 has a tub",
        "",
    ] {
        assert!(!opens_id(held), "{held}");
    }
}

// Would catch an id kept from the two patterns that say whose it is, by which another feature's is read as this one's, and a text with no id
// that has them built.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn the_patterns_of_an_id_s_owner_are_built_for_a_text_that_holds_an_id() {
    for read in [
        "feature 204's D5",
        "444 T20's FR-043",
        "D1 and D3 in 999's plan",
        "134 SC-002a",
    ] {
        assert!(QUALIFIED.is_match(read), "{read}");
    }
    for read in [
        "house style's D11",
        "the spec's FR-002",
        "the plan's SC-002",
    ] {
        assert!(NAMED.is_match(read), "{read}");
    }
    for plain in [
        "DONE, as the page's own Details say",
        "204 pages of FR and SC",
    ] {
        let built = [&QUALIFIED, &NAMED].map(|p| p.on(plain).is_some());
        assert_eq!(built, [false, false], "{plain}");
    }
}

mod carried;

// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.histories_open_to_the_reviewer.
#[test]
fn a_paragraph_ends_at_the_next_heading_and_a_reader_is_told_of_the_histories() {
    let got = super::paragraphs_at("D1 one\n## H\n", |_| true, &super::DECISION);
    assert!(!format!("{got:?}").contains("## H"));
    let held = "### T01 Questions: any work (docs/process/question-lists/x.md)\n";
    assert!(super::but_named(&[held], true).contains("histories"));
}
