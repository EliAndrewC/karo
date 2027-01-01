# times the tests of crates that have both an ordinary and a coverage build
B=~/.cache/l7r-cargo-target/b2; C=$B/cover-joined/target/debug/deps
for p in karo_text:guard/shared/text karo_records:guard/shared/records karo_gate_core:gate/crates/core karo_gate_land_hand_in:gate/crates/land_hand_in karo_gate_process_claims:gate/crates/process_claims karo_gate_process_review:gate/crates/process_review karo_gate_comments:gate/crates/comments; do n=${p%%:*}; d=/karo/.worktrees/b2/rust/${p#*:}
e=$(find ~/.cache/l7r-cargo-target/b[0-9]*/debug/deps -maxdepth 1 -name "$n-*" -perm -u+x -type f ! -name '*.*' -newermt 2026-12-31 -printf '%T@ %p\n' 2>/dev/null|sort -n|tail -1|cut -d' ' -f2)
c=$(find $C -name "$n-*" -perm -u+x -type f ! -name '*.*'|head -1)
[ -n "$e" ] && [ -n "$c" ] || { echo "== $n: no pair"; continue; }
echo "== $n"; (cd $d; timeout 40 python3 /tmp/538-t42-r/ratio.py $e $c $d 3); done
