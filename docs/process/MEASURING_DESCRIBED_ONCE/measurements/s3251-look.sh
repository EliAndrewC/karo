#!/usr/bin/env bash
# Prints S3251's three figures: problems check measurement-doc has with what S3251 named, targets named, modules named.
out=$(scripts/gates/karo-gate.sh check measurement-doc . 2>&1)
own='make (changes-short|doc-checks|expected-suites|fixed-compile|overload|process-review|process-review-answered|process-review-report|reviewer-step|start-load|step-times|suite-lines|usage-report|words-said)`|`(doc-checks|gm-said|goals|hooks-orphans|scratch-build|work-mode)`|(words_said|template|reviewer_step)\.rs '
echo "own problems $(grep -cE "$own" <<<"$out")"
echo "targets named $(sed -nE 's/.* ([0-9]+) measurement targets named.*/\1/p' <<<"$out")"
echo "modules named $(sed -nE 's/.* ([0-9]+) modules named.*/\1/p' <<<"$out")"
