#!/bin/bash
# copies the named prepared cases into the arm that has the tried step, their paths rewritten to the copy
A=$1; W=/ext/builds/scratch/standalone-s3462-with; mkdir -p $W; shift
for n in "$@"; do [ -d $W/$n ] && continue
 cp -r $A/$n $W/$n; rm -f $W/$n/run-*; grep -rlIF "$A/$n" $W/$n/inputs $W/$n/prompt.txt $W/$n/meta.json $W/$n/$n-*/.git/config 2>/dev/null | xargs -r sed -i "s#$A/$n#$W/$n#g"
 rm -f $W/$n/recorded-reply.md; echo "$n left: $(grep -rlF "$A" $W/$n/inputs $W/$n/prompt.txt $W/$n/meta.json | wc -l)"; done
