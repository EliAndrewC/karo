#!/bin/bash
# wall.sh <command...>: runs it as this user where /karo is an empty repository, not writable, and /diagram and /tmp are throwaways of this
# run it may write to; ends 3 where that cannot be made
b=/ext/builds/scratch/standalone-s2868-trial; own=$(mktemp -d "$b/diagram-XXXXXX") && git init -q "$own" && mkdir -p "$own/.git/l7r-tmp-kept"/{builders,l7r-check,l7r-pass,tasks,top} "$own-tmp" "$own-tools" || exit 3
ln -s /diagram/.git/l7r-tmp-kept/l7r-check /diagram/.git/l7r-tmp-kept/l7r-pass "$own-tmp/"; chmod 1777 "$own-tmp"
exec unshare -rm bash -c '
u=$1 g=$2 e=$3 own=$4; shift 4
mount --bind "$e" /karo && mount -o remount,bind,ro /karo && mount --bind "$own" /diagram && mount --bind "$own-tmp" /tmp && mount --bind "$own-tools" /home/agent/.cache/l7r-tools || exit 3
[ "$(ls -A /karo /diagram | grep -c rust)" = 0 ] || exit 3
exec unshare --user --map-user="$u" --map-group="$g" "$@"' wall "$(id -u)" "$(id -g)" "$b/empty" "$own" "$@"
