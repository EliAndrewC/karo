#!/bin/bash
# gives each copied case's clone the name that model-trial works out from its new path, in the files that name it too
for c in "$1"/*/; do c=${c%/}; n=$(basename $c); h=$(printf %s "$c" | sha256sum | cut -c1-8); o=$(ls $c | grep -E "^$n-[0-9a-f]{8}$")
 [ "$o" = "$n-$h" ] && continue; mv $c/$o $c/$n-$h; grep -rlIF "$o" $c/inputs $c/prompt.txt $c/meta.json | xargs -r sed -i "s#$o#$n-$h#g"; echo "$o -> $n-$h"; done
