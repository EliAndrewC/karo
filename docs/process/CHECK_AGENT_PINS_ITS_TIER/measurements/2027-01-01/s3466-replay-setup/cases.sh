#!/bin/bash
# prepares each of S3426's 14 cases anew with this tree's tool and records an empty verdict in each copy by the command its bundle gives
D=/ext/builds/scratch/standalone-s3466-trial; mkdir -p $D; cd /karo/.worktrees/b4
while read -r _ name _ _ _ path; do
  out=$D/$name; [ -d $out ] || KARO_GATE_OWN_BUILD=1 scripts/gates/karo-gate.sh measure model-trial prepare "$path" $out --effort low > $D/$name.log 2>&1
  tree=$(ls -d $out/$name-*); m=$(ls $out/inputs/*/MANIFEST.md)
  sha=$(grep -o 'section_sha256": "[0-9a-f]*' $m | grep -o '[0-9a-f]*$'); was=$(grep -m1 -o 'sha256 [0-9a-f]*' ${m%MANIFEST.md}blocks.md | cut -d' ' -f2)
  echo "{\"section_sha256\": \"$sha\", \"decisions\": []}" > $D/$name.json
  cmd=$(grep -o 'plan-verdict F=[^ ]* TASK=[^ ]*' $m)
  said=$(env -u SPECIFY_FEATURE -u SPECIFY_FEATURE_DIRECTORY KARO_GATE_AS_BUILT=$out/bin/karo-gate make -C $tree $cmd FILE=$D/$name.json AS=plan-review 2>&1 | grep plan-verdict: | tail -1)
  echo "$name hash_kept=$([ "$sha" = "$was" ] && echo yes || echo no) | $said"
done < docs/process/REVIEWER_CALIBRATION/measurements/2026-12-31/s3426-past-faults/scripts/cases.tsv
