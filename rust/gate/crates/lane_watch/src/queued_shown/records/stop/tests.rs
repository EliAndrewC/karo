use super::{read, Words};

// The feature of a stopped task, the tasks its stop names, its words, and how they are to be read.
type Row = (&'static str, &'static str, &'static str, Words);

// Every stop of the lane's log up to 2027-01-02T04:00Z that names tasks and no time, in its order.
const REAL: [Row; 40] = [
    (
        "523",
        "523 T92",
        "523 T92, in progress in /diagram/.worktrees/b4, builds this task inside its own (its plan section holds `Built here: T97`), so held until 523 T92 lands",
        Words::Landing,
    ),
    (
        "498",
        "498 T12",
        "T12's move script, which the trial runs, has not landed - until 498 T12 lands",
        Words::Landing,
    ),
    (
        "standalone",
        "498 T36",
        "it waits on 498 T14 and 498 T36, both open, until 498 T36 lands (T14, being built in b9, comes first)",
        Words::Landing,
    ),
    (
        "498",
        "standalone S128",
        "FR-010 lets it go only once every working tree and waiting hand-in has the move (c719257a49), and SC-006's command prints 57 of 82 worktrees, a live builder's among them - until standalone S128 lands",
        Words::Unplaced,
    ),
    (
        "standalone",
        "standalone S1334",
        "the whole of it is built inside S1334's kept, unlanded work, until standalone S1334 lands",
        Words::Landing,
    ),
    (
        "503",
        "503 T71",
        "503 T71, which it waits on, was reverted on staging and develop (b565cd198a) after this tree was based on it (a7050d3c89), so `.settings/CLAUDE.md` and `scripts/CLAUDE.md` would be swept against files that have gone back, until 503 T71 land",
        Words::Landing,
    ),
    (
        "standalone",
        "standalone S862, standalone S1111, standalone S2320, standalone S1982, standalone S2301, standalone S2326, standalone S1977, standalone S2298, standalone S1974, standalone S2327, standalone S2311",
        "its title waits for the trees handed out before S2312, 11 of them still held, until S862, S1111, S2320, S1982, S2301, S2326, S1977, S2298, S1974, S2327 and S2311 land",
        Words::Unplaced,
    ),
    (
        "standalone",
        "standalone S2320, standalone S2366",
        "until S2320 and S2366 land (both are on staging alone, and no build that builders run holds either at 2026-12-28T11:44Z)",
        Words::Landing,
    ),
    (
        "standalone",
        "standalone S2415",
        "the hand-in, whose green of rust/gate/crates/checks is red for a cap on tests that S2084 passed and S2415's builder is mending in b9, until S2415 lands",
        Words::Landing,
    ),
    (
        "standalone",
        "standalone S1686",
        "its title says not before S1686 lands, and S1686 is open on develop and staging with check-tier-checks still `rust-changed` alone, until S1686 lands",
        Words::Landing,
    ),
    (
        "standalone",
        "standalone S2505",
        "its lines are to be taken from the arms of S2505, still being run, until S2505 lands",
        Words::Landing,
    ),
    (
        "standalone",
        "standalone S2565",
        "the GM has not said that one in five may be judged, which its title makes the condition",
        Words::Cannot,
    ),
    (
        "standalone",
        "standalone S2645",
        "its line starts it once the plan review's first 30 live reviews on Sonnet are read, and none is recorded yet, until S2645 lands",
        Words::Cannot,
    ),
    (
        "532",
        "532 T24",
        "the hand-in and the first real start of `l7r-maps-bundles`, which need the launcher arm that F532.T24 builds, until 532 T24 lands",
        Words::Landing,
    ),
    (
        "532",
        "532 T77",
        "F532.T77, ejected from staging as red (92933ff79f), has to land again first`",
        Words::Landing,
    ),
    (
        "standalone",
        "standalone S2861",
        "until S2861 lands",
        Words::Landing,
    ),
    (
        "standalone",
        "532 T28",
        "NOT met: 34 rows of docs/process/claims-index.json still cite 9 decisions the map project holds (expected 0)",
        Words::Unplaced,
    ),
    (
        "standalone",
        "standalone S2896",
        "the suite stands in /diagram alone, which this builder may not write",
        Words::Unplaced,
    ),
    (
        "534",
        "534 T02",
        "534 T02 is on staging but not on develop, so older tools still read the line",
        Words::Landing,
    ),
    (
        "532",
        "532 T35",
        "until T35 lands",
        Words::Landing,
    ),
    (
        "532",
        "standalone S3256, standalone S3266, standalone S3267",
        "",
        Words::Unplaced,
    ),
    (
        "standalone",
        "standalone S3254",
        "it is to use S3254's `list_or_own`, which staging holds and develop does not",
        Words::Landing,
    ),
    (
        "standalone",
        "standalone S3274",
        "until S3274 lands",
        Words::Landing,
    ),
    (
        "532",
        "standalone S3290, standalone S3292, standalone S3293",
        "NOT met: the count is not at zero, until S3290, S3292 and S3293 land",
        Words::Unplaced,
    ),
    (
        "532",
        "standalone S3309",
        "NOT met: the sample is not yet a worked project, so no proof could run, until S3309 lands",
        Words::Unplaced,
    ),
    (
        "standalone",
        "535 T04",
        "needs an Opus builder`",
        Words::Unplaced,
    ),
    (
        "534",
        "standalone S3354",
        "the promotion report it is built from (S3354) is on neither develop nor staging",
        Words::Landing,
    ),
    (
        "537",
        "537 T02",
        "NOT met: the review is still off and its first run unread, since `make step-times` cannot run here before T02's mend is on develop, until 537 T02 lands",
        Words::Landing,
    ),
    (
        "standalone",
        "standalone S3351",
        "the task starts after S3351, whose guard is uncommitted in /karo/.worktrees/b3 and on neither develop nor staging, until S3351 lands",
        Words::Landing,
    ),
    (
        "standalone",
        "standalone S3431",
        "a builder may not start the note-mark-check agent, which the task needs",
        Words::Unplaced,
    ),
    (
        "standalone",
        "standalone S2629",
        "",
        Words::Unplaced,
    ),
    (
        "standalone",
        "535 T18",
        "S3437 starts after 535 T18, which is open and unbuilt on develop and staging, until 535 T18 lands",
        Words::Landing,
    ),
    (
        "standalone",
        "standalone S3618",
        "until S3618 lands",
        Words::Landing,
    ),
    (
        "standalone",
        "standalone S3697",
        "only the closing of S2137's box is open and the hand-in refuses it on develop's tools, until S3697 lands",
        Words::Landing,
    ),
    (
        "standalone",
        "534 T26",
        "the GM's ruling of 2027-01-01 puts every such split in 534 T26, done once shortly before validation is turned on and not before, until 534 T26 lands",
        Words::Landing,
    ),
    (
        "standalone",
        "534 T26",
        "until F534.T26 lands",
        Words::Landing,
    ),
    (
        "536",
        "536 T12",
        "the list holds 108 rows from 20 of 89 crates, and 1474 of the 1731 tests timed alone there are not read, until 536 T12 lands",
        Words::Unplaced,
    ),
    (
        "536",
        "536 T12",
        "until F536.T12 lands",
        Words::Landing,
    ),
    (
        "538",
        "538 T48, 538 T51",
        "two pieces were handed in with listed lines still untested, until 538 T48 and T51 land",
        Words::Landing,
    ),
    (
        "538",
        "538 T52",
        "11 of the listed lines, in `land_carry`, are still untested and 538 T52 is at work on them in b4",
        Words::Landing,
    ),
];

fn after(names: &str) -> Vec<String> {
    names.split(", ").map(super::super::same).collect()
}

// Would catch: a stop for data, a count or the GM's word read as a wait on the task it names, a plain wait on tasks read as such a stop, and
// words that tell neither read as either. Eleven of the forty tell neither; what a wait on a count of files or a plain refusal needs, no record says.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn each_real_stop_is_read_as_its_words_say() {
    for (key, names, why, is) in REAL {
        assert_eq!(read(why, key, &after(names)), is, "{names}: {why}");
    }
}

// Would catch: a stop for a date or a number of runs made good by a task named beside it, with the words that stops with no task have given.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_named_task_makes_no_such_stop_good() {
    for why in [
        "process-format and fix-reader have run 0 times each on Sonnet, ten each are asked",
        "NOT met: 100 live runs of `session-desk` at low (0 so far",
        "NOT met: ten Sonnet builders that mend failing tests ended (0 so far",
        "the trial has no data yet",
        "its condition, ten runs each on Sonnet, is unmet (0 of 10 for all three agents)",
        "only about 170 of the 1,000 turns exist, and all of them are asked",
        "the twenty done tasks that its line waits for do not exist yet",
        "it needs a whole day of S2 on develop",
    ] {
        for said in [why.to_owned(), format!("{why}, until S2 lands")] {
            let is = read(&said, "standalone", &after("standalone S2"));
            assert_eq!(is, Words::Cannot, "{said}");
        }
    }
    let t = karo_os::iso::epoch("2027-01-05T16:00:00Z");
    for why in [
        "not before 2027-01-05T16:00Z, until S2 lands",
        "until S2 lands and until 2027-01-05T16:00Z",
    ] {
        let is = read(why, "standalone", &after("standalone S2"));
        assert_eq!(is, Words::Date(t), "{why}");
    }
}

// Would catch: words of no listed form read as good for the landing beside them, and a landing of another task than the stop names.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn words_nobody_can_place_are_not_a_landing() {
    for why in [
        "",
        "the moon is not full, until S2 lands",
        "until S9 lands",
        "S2's figures are asked first, until S2 lands",
        "two tasks are still to be written",
    ] {
        let is = read(why, "standalone", &after("standalone S2"));
        assert_eq!(is, Words::Unplaced, "{why}");
    }
}
