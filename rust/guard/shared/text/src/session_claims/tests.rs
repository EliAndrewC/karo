use super::*;

// Catches the shell reader, which runs where no binary does, left at a path the map has moved from.
#[test]
fn the_shell_reader_spells_the_same_place() {
    let at = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../scripts/hooks/lib/failed-open-log.sh");
    let sh = std::fs::read_to_string(at).unwrap();
    let (dir, file) = (DIR, file(Path::new("$main"), "$sid"));
    assert!(sh.contains(&format!("claim={}", file.display())), "{dir}");
}
