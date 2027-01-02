// The disks' history: each sample's readings of every disk file system the container has mounted ([`sampled`]) and the report's lines on
// them ([`lines`]). The laptop's drive, the image on it and the external drive are each one; a write to the image is one to the laptop's
// drive too, so their bytes are never added.
//
// The journal's commit time is the kernel's own running average, in which the last commit weighs a quarter (jbd2 keeps no other figure as
// fine): many slow commits raise it, and a single long one that several short ones follow before the next sample may not show at all.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;

use serde_json::{Map, Value};

use super::read;
use super::report::{median, GIB};

// The field of a sample that holds the disks, each by its device's name.
const KEY: &str = "disks";
// Bytes a user may still write, the bytes written since the machine started (or the disk was plugged in), and of the journal the commits
// since it was mounted and the running average of their time in microseconds.
const FREE: &str = "free";
const WROTE: &str = "wrote";
const COMMITS: &str = "commits";
const COMMIT_US: &str = "commit_us";
// The bytes in a sector as `/proc/diskstats` counts them, whatever the disk's own are.
// PROCESS: NONE (the kernel's unit, no process decision)
const SECTOR: u64 = 512;
// PROCESS: NONE (a unit, no process decision)
const MIB: f64 = 1_048_576.0;

// `struct statvfs` of 64-bit glibc as its words: the size of a fragment is the second, the fragments free to a user the fifth.
type Statvfs = [u64; 16];

extern "C" {
    fn statvfs(path: *const std::ffi::c_char, buf: *mut Statvfs) -> i32;
}

// The bytes free to a user on the file system at `place`, asked of the kernel: a `df` a sample would be a process a sample.
fn free(place: &str) -> Option<u64> {
    let path = std::ffi::CString::new(Path::new(place).as_os_str().as_bytes()).ok()?;
    let mut buf: Statvfs = [0; 16];
    // SAFETY: statvfs(3) reads the path and writes its 112 bytes, which `buf` holds
    let code = unsafe { statvfs(path.as_ptr(), &raw mut buf) };
    (code == 0).then(|| buf[1] * buf[4])
}

// The commits and their time from the `info` of the journal of device `name`, whose folder is `<name>-<the journal's inode>`.
fn journal(proc: &Path, name: &str) -> Option<(u64, u64)> {
    let dir = std::fs::read_dir(proc.join("fs/jbd2")).ok()?;
    let own = dir.flatten().find(|e| {
        let folder = e.file_name();
        let of = folder.to_str().and_then(|f| f.rsplit_once('-'));
        of.is_some_and(|(device, _)| device == name)
    })?;
    let info = read(&own.path().join("info"));
    let figure = |tail: &str| {
        info.lines()
            .find_map(|l| l.trim().split_once(tail)?.0.parse().ok())
    };
    Some((
        figure(" transactions (")?,
        figure("us average transaction commit time")?,
    ))
}

// The sample's disks, each mounted device once; a figure that cannot be read is left out, and the field with them where no disk is mounted.
#[must_use]
pub fn sampled(proc: &Path) -> Map<String, Value> {
    let (mounts, stats) = (
        read(&proc.join("self/mountinfo")),
        read(&proc.join("diskstats")),
    );
    let mut disks = Map::new();
    for mount in mounts.lines() {
        // the place is the fifth word; the device the second behind the dash that ends the optional ones
        let (Some(place), Some(name)) = (
            mount.split(' ').nth(4),
            mount
                .split_once(" - ")
                .and_then(|(_, source)| source.split(' ').nth(1)?.strip_prefix("/dev/")),
        ) else {
            continue;
        };
        if disks.contains_key(name) {
            continue;
        }
        let wrote = stats.lines().find_map(|l| {
            let words: Vec<&str> = l.split_whitespace().collect();
            let sectors: u64 = words.get(9).filter(|_| words[2] == name)?.parse().ok()?;
            Some(sectors * SECTOR)
        });
        let (commits, commit_us) = journal(proc, name).unzip();
        let read = [
            (FREE, free(place)),
            (WROTE, wrote),
            (COMMITS, commits),
            (COMMIT_US, commit_us),
        ];
        let read: Map<String, Value> = read
            .into_iter()
            .filter_map(|(key, n)| Some((key.to_owned(), Value::from(n?))))
            .collect();
        disks.insert(name.to_owned(), Value::Object(read));
    }
    let mut out = Map::new();
    if !disks.is_empty() {
        out.insert(KEY.to_owned(), Value::Object(disks));
    }
    out
}

// The seconds and the rise of a counter between each two samples no more than `gap_s` apart, one that fell (a disk mounted again, the
// machine started again) left out.
fn rises(read: &[(f64, f64)], gap_s: f64) -> Vec<(f64, f64)> {
    read.windows(2)
        .map(|w| (w[1].0 - w[0].0, w[1].1 - w[0].1))
        .filter(|(secs, rise)| *secs > 0.0 && *secs <= gap_s && *rise >= 0.0)
        .collect()
}

// The report's lines over `rows`, each a sample's time and fields: one a disk, which says of each figure that it could not be read.
#[must_use]
pub fn lines(rows: &[(f64, &Map<String, Value>)], gap_s: f64) -> String {
    let mut by_disk: BTreeMap<&str, Vec<(f64, &Value)>> = BTreeMap::new();
    for (at, row) in rows {
        for (name, disk) in row
            .get(KEY)
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
        {
            by_disk.entry(name).or_default().push((*at, disk));
        }
    }
    if by_disk.is_empty() {
        return "  disks: not in these samples (written since S1631)\n".to_owned();
    }
    let mut out = String::new();
    for (name, samples) in by_disk {
        let of = |key: &str| -> Vec<(f64, f64)> {
            samples
                .iter()
                .filter_map(|(at, disk)| Some((*at, disk[key].as_f64()?)))
                .collect()
        };
        let space = of(FREE);
        let free = match (space.first(), space.last()) {
            (Some(was), Some(is)) => {
                let least = space.iter().map(|s| s.1).fold(f64::INFINITY, f64::min);
                let [was, is, least] = [was.1, is.1, least].map(|b| b / GIB);
                format!(
                    "free {was:.1} GiB at the first, {is:.1} at the last, {least:.1} at the least"
                )
            }
            _ => "free space could not be read".to_owned(),
        };
        // a counter's mean rate over the spans, its highest in one, and its whole rise
        let rate = |key: &str| {
            let spans = rises(&of(key), gap_s);
            let secs: f64 = spans.iter().map(|s| s.0).sum();
            let rose: f64 = spans.iter().map(|s| s.1).sum();
            let most = spans.iter().map(|s| s.1 / s.0).fold(0.0, f64::max);
            (!spans.is_empty()).then(|| (rose / secs, most, rose))
        };
        let wrote = rate(WROTE).map_or_else(
            || "writes could not be read".to_owned(),
            |(mean, most, rose)| {
                let (mean, most, rose) = (mean / MIB, most / MIB, rose / GIB);
                format!("written {rose:.2} GiB, {mean:.1} MiB a second at the mean, {most:.1} between two samples at the most")
            },
        );
        let mut times: Vec<f64> = of(COMMIT_US).iter().map(|s| s.1 / 1000.0).collect();
        times.sort_by(f64::total_cmp);
        let journal = match (rate(COMMITS), times.last()) {
            (Some((mean, ..)), Some(most)) => format!(
                "journal {:.1} commits a minute, each {:.1} ms at the median of the kernel's running average, {most:.1} at the most",
                mean * 60.0,
                median(&times)
            ),
            _ => "journal could not be read (no entry in /proc/fs/jbd2, or too few samples)".to_owned(),
        };
        let _ = writeln!(
            out,
            "  disk {name}, over {} samples: {free}; {wrote}; {journal}",
            samples.len()
        );
    }
    out
}

#[cfg(test)]
mod tests;
