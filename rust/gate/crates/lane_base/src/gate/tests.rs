use super::*;

#[test]
fn the_gate_s_binary_is_known_by_its_name_and_a_test_harness_is_none() {
    for p in [
        "/b/karo-gate",
        "/b/karo-gate (deleted)",
        "/b/karo-gate-lane",
    ] {
        assert!(is_gate(Path::new(p)), "{p}");
    }
    for p in [
        "/b/karo_gate_lane-0f3a",
        "/b/karo_gate-0f3a",
        "/b/karo-gate.sh",
        "/b/karo-gate-land",
        "/",
    ] {
        assert!(!is_gate(Path::new(p)), "{p}");
    }
    assert_eq!(exe(), None);
}

// Catches another program, a test harness among them, taken for the gate's own.
#[test]
fn only_the_gate_s_own_binary_is_given() {
    let own = std::path::PathBuf::from("/t/karo-gate");
    assert_eq!(super::gates(Some(own.clone())), Some(own));
    assert_eq!(super::gates(Some("/t/karo_gate_lane-1".into())), None);
}
