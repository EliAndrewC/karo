// A builder's own task's scratch, in `/tmp` and on the large disks: its own passes, another task's is refused naming its own.

use std::path::{Path, PathBuf};

use super::{refusal, world};

// The brief names `/tmp/<feature>-t<n>-*`. Catches a builder's own such file refused, another task's or feature's passed, and a link there
// that leads into a tree.
// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn its_own_tasks_scratch_in_tmp_passes_and_another_s_is_refused_naming_its_own() {
    let w = world("own-scratch", &["T06"], "");
    for own in [
        "/tmp/470-t06-notes.txt",
        "/tmp/470-t06-exp/a/b.rs",
        "/tmp/470-t06.pl",
    ] {
        assert!(w.write(Path::new(own)).is_empty(), "{own}");
        assert!(w.bash(&format!("make x > {own} 2>&1")).is_empty(), "{own}");
    }
    for other in [
        "/tmp/470-t07-notes.txt",
        "/tmp/471-t06-notes.txt",
        "/tmp/470-t061-notes.txt",
        "/tmp/t06-notes.txt",
        "/tmp/x/470-t06-notes.txt",
        "/tmp/470-t06-exp/../notes.txt",
    ] {
        let said = w.write(Path::new(other));
        let text = refusal(&said).expect(other);
        assert!(text.contains("`/tmp/470-t06-*`"), "{text}");
        // the escape's reason rule, or a one-word reason is refused a second time
        assert!(text.contains("2+ words, 8+ characters"), "{text}");
    }
    let link = PathBuf::from(format!("/tmp/470-t06-link-{}", std::process::id()));
    std::os::unix::fs::symlink(&w.clone, &link).unwrap();
    let said = w.write(&link.join("x.rs"));
    std::fs::remove_file(&link).unwrap();
    assert!(refusal(&said).is_some());
}

// Catches a builder refused the large scratch place its rules send it to, or let into another task's or the rest of that folder.
// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn its_own_tasks_large_scratch_on_the_repository_s_disk_passes_and_another_s_is_refused() {
    let w = world("large-scratch", &["T06"], "");
    let kept = w.clone.join(".git/karo-tmp-kept");
    let own = kept.join("builders/470-t06-replay");
    assert!(w.write(&own.join("a/notes.txt")).is_empty());
    let copy = format!("cp -r {} {}", w.tree.display(), own.display());
    assert!(w.bash(&copy).is_empty());
    for other in ["builders/470-t07-replay", "470-t06-replay", "top/x"] {
        let said = w.write(&kept.join(other).join("a.txt"));
        let text = refusal(&said).expect(other);
        assert!(text.contains("/karo-tmp-kept/builders/470-t06-*`"));
    }
}

// Catches a builder refused the external drive's place its brief names, or let into another task's there; and the refusal naming the other.
// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn its_large_scratch_on_the_external_drive_passes_while_the_drive_is_there() {
    let w = world("drive-scratch", &["T06"], "");
    let drive = w.clone.with_file_name("drive");
    std::fs::create_dir_all(&drive).unwrap();
    // the settings are read in the coordinator's tree, as the registry names it
    let home = karo_lane_facts::knobs::clone_of(&w.clone.join(".git")).join(".settings");
    std::fs::create_dir_all(&home).unwrap();
    let list = serde_json::json!({
        "builds-inside": {"takes": "trees", "default": "none"},
        "builds-outside-at": {"takes": "folder", "default": drive}
    });
    std::fs::write(home.join("knobs.json"), list.to_string()).unwrap();
    let own = drive.join("scratch/470-t06-copy/a.txt");
    assert!(refusal(&w.write(&own)).is_some());
    std::fs::write(drive.join(".karo-drive-present"), "").unwrap();
    assert!(w.write(&own).is_empty());
    let kept = w
        .clone
        .join(".git/karo-tmp-kept/builders/470-t06-copy/a.txt");
    assert!(w.write(&kept).is_empty());
    // the tools' compile folder of that copy, on the drive too (S2985)
    let name = drive.display().to_string().replace('/', "+");
    let compiled = |t: &str| {
        drive.join(format!(
            "l7r-tools/projects/{}+scratch+470-{t}-copy",
            &name[1..]
        ))
    };
    assert!(w.write(&compiled("t06").join("target/a")).is_empty());
    assert!(refusal(&w.write(&compiled("t07").join("target/a"))).is_some());
    // its copy's build folder under a home that stands in another task's large scratch (S3598), and that task's own there
    let home = drive.join("scratch/470-t07-home/.cache/l7r-cargo-target");
    assert!(w.write(&home.join("470-t06-old/a")).is_empty());
    assert!(refusal(&w.write(&home.join("470-t07-old/a"))).is_some());
    let said = w.write(&drive.join("scratch/470-t07-copy/a.txt"));
    let text = refusal(&said).unwrap();
    assert!(text.contains("/drive/scratch/470-t06-*`"), "{text}");
}

// The folder its large scratch stands in is made beside the copy, and a copy's build folder is its own. Catches either refused (S2621), and
// that folder or another task's build removed.
// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn the_large_scratch_s_folder_is_made_and_its_copies_builds_are_its_own() {
    let w = world("copies", &["T06"], "");
    let kept = w.clone.join(".git/karo-tmp-kept/builders");
    let make = format!("mkdir -p {}", kept.display());
    assert!(w.bash(&make).is_empty());
    std::fs::create_dir_all(&kept).unwrap();
    assert!(w.bash(&make).is_empty());
    assert!(refusal(&w.bash(&format!("rm -r {}", kept.display()))).is_some());
    let builds = "/home/x/.cache/l7r-cargo-target";
    assert!(w.bash(&format!("rm -rf {builds}/470-t06-clone")).is_empty());
    for other in ["470-t07-clone", "b2", ""] {
        let said = w.bash(&format!("rm -rf {builds}/{other}"));
        assert!(refusal(&said).is_some(), "{other}");
    }
    // the programs the tools keep for the copy (S2985), and those of another task's and of a project
    let name = kept.display().to_string().replace('/', "+");
    let programs = format!("/home/x/.cache/l7r-tools/projects/{}", &name[1..]);
    assert!(w
        .bash(&format!("rm -rf {programs}+470-t06-copy"))
        .is_empty());
    for other in [format!("{programs}+470-t07-copy"), programs.clone()] {
        let said = w.bash(&format!("rm -rf {other}"));
        assert!(refusal(&said).is_some(), "{other}");
    }
}
