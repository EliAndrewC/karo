use karo_os::tempdir::TempDir;
use serde_json::{json, Map, Value};

use super::super::tests::put;
use super::{free, lines, sampled};

// Catches a device mounted twice told twice, a file system in memory or an overlay told as a disk, a partition's writes read for its
// drive's, sectors read for bytes, one journal read for another's, and a figure that cannot be read kept as a zero.
#[test]
fn a_sample_holds_each_disk_once_with_what_can_be_read_of_it() {
    let dir = TempDir::new("sampler-disks");
    let proc = dir.join("proc");
    assert!(sampled(&proc).is_empty());
    let here = dir.to_string_lossy();
    put(
        &proc.join("self/mountinfo"),
        &format!(
            "1 0 0:57 / / rw - overlay overlay rw\n2 1 0:69 / /dev rw - tmpfs tmpfs rw\ncut short\n\
             3 1 259:3 /a {here} rw master:1 - ext4 /dev/nvme0n1p3 rw\n4 1 259:3 /b /nowhere rw - ext4 /dev/nvme0n1p3 rw\n\
             5 1 7:17 / /no/such/place rw - ext4 /dev/loop17 rw\n"
        ),
    );
    put(
        &proc.join("diskstats"),
        " 259 0 nvme0n1 1 2 3 4 5 6 900 8 0 0 0\n 259 3 nvme0n1p3 1 2 3 4 5 6 100 8 0 0 0\n 7 1\n",
    );
    put(
        &proc.join("fs/jbd2/nvme0n1p3-8/info"),
        "2045456 transactions (2045425 requested), each up to 65536 blocks\naverage: \n  7ms waiting for transaction\n  \
         34ms logging transaction\n  2108us average transaction commit time\n  1272 handles per transaction\n",
    );
    let mut got = Value::Object(sampled(&proc));
    let space = got["disks"]["nvme0n1p3"]["free"].take();
    assert!(space.as_u64().is_some_and(|b| b > 0), "{space}");
    assert_eq!(
        got,
        json!({"disks": {
            "nvme0n1p3": {"free": null, "wrote": 51_200, "commits": 2_045_456, "commit_us": 2108},
            "loop17": {}
        }})
    );
}

// Catches the words of `struct statvfs` read out of place: `df` says the same of the same file system, but for what is written between
// the two.
#[test]
fn the_free_space_is_what_df_says() {
    let out = std::process::Command::new("df")
        .args(["-B1", "--output=avail", "/"])
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    #[expect(clippy::cast_precision_loss, reason = "bytes of a disk")]
    let (said, got) = (
        text.lines().nth(1).unwrap().trim().parse::<f64>().unwrap(),
        free("/").unwrap() as f64,
    );
    assert!((said - got).abs() < 5e9, "df {said}, statvfs {got}");
    assert_eq!(free("a\0b"), None);
}

// Catches bytes booked over a gap or a counter that fell, a rate over the wrong seconds, and a disk's missing figure told as 0.
#[test]
fn the_report_tells_each_disk_and_says_what_was_not_read() {
    let gib = 1_u64 << 30;
    let row = |free: u64, wrote: u64, commits: u64, us: u64| {
        let whole =
            json!({"free": free * gib, "wrote": wrote * gib, "commits": commits, "commit_us": us});
        json!({"disks": {"a": whole, "b": {}}})
    };
    let rows = [
        row(50, 10, 100, 2000),
        row(40, 11, 110, 9000),
        // started again, then a gap
        row(45, 0, 0, 3000),
        row(44, 900, 900, 4000),
    ];
    let at = [0.0, 10.0, 20.0, 1000.0];
    let rows: Vec<(f64, &Map<String, Value>)> = at
        .into_iter()
        .zip(rows.iter().map(|r| r.as_object().unwrap()))
        .collect();
    assert_eq!(
        lines(&rows, 120.0),
        "  disk a, over 4 samples: free 50.0 GiB at the first, 44.0 at the last, 40.0 at the least; written 1.00 GiB, 102.4 MiB a second \
         at the mean, 102.4 between two samples at the most; journal 60.0 commits a minute, each 3.5 ms at the median of the kernel's \
         running average, 9.0 at the most\n  disk b, over 4 samples: free space could not be read; writes could not be read; journal \
         could not be read (no entry in /proc/fs/jbd2, or too few samples)\n"
    );
    let none = Map::new();
    assert_eq!(
        lines(&[(0.0, &none)], 120.0),
        "  disks: not in these samples (written since S1631)\n"
    );
}
