# Finds whether the trials tests pass where only the two declared settings are seen, by a view of the folder private to this process.
set -e
V=$(mktemp -d /tmp/standalone-s3369-view-XXXX); cp -r .settings/sheets .settings/results.json $V/
mount --bind $V .settings; ls .settings
B=$(ls -t /ext/builds/b5/debug/deps/karo_gate_trials-* | grep -v '\.[a-z]*$'|head -1)

cd rust/gate/crates/trials
for i in 1 2 3; do CARGO_MANIFEST_DIR=$PWD timeout 20 setpriv --bounding-set=-all --inh-caps=-all $B 2>&1 | grep -E "test result|FAILED|panicked" -A3; done
