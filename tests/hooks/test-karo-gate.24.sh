#!/usr/bin/env bash
# test-karo-gate.24.sh - WHERE A NEW BUILD FOLDER STANDS (S2911; scripts/hooks/lib/build-folder.sh): on the external drive, but for what the
# setting keeps inside. The drive and the account's home are folders.
# Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch TMP; trap 'rm -rf "$TMP"' EXIT
FAILED=0
is() { if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi; }
. "$ROOT/scripts/hooks/lib/build-folder.sh"
getent() { echo "a:x:$UID:$UID::$TMP/home:/bin/sh"; }
C="$TMP/home/.cache/l7r-cargo-target" T="$TMP/tree" X="$TMP/ext"; mkdir -p "$C" "$T/.settings" "$X"; touch "$X/.karo-drive-present"
# the real list, its drive a folder: a row whose form the function no longer reads fails here
sed "s|\"default\": \"/ext/builds\"|\"default\": \"$X\"|" "$ROOT/.settings/knobs.json" > "$T/.settings/knobs.json"
# at <name>: the folder made, then where it leads: a path, or `plain`
at() { build_folder "$T" "${2:-$C}/$1"; if [ -L "${2:-$C}/$1" ]; then readlink "${2:-$C}/$1"; elif [ -d "${2:-$C}/$1" ]; then echo plain; else echo none; fi; }
is "a copy's: outside" "$X/copy" "$(at copy)"
mkdir "$X/copy/kept"; is "...and left as it is" "$X/copy kept" "$(at copy) $(ls "$C/copy")"
mkdir "$C/there"; is "one that is there stays" plain "$(at there)"
is "one named as another folder of the drive's" plain "$(at scratch)"
is "one of another home is not made" none "$(at copy "$TMP/other")"
mkdir -p "$X/old/half"; is "what an unplugged drive left is not taken over" "$X/old " "$(at old) $(ls "$C/old")"
rm -r "$X/old"; is "a link to a folder that is gone: made again" "$X/old" "$(at old)"
printf '[a]\nstate = "all"\n\n[builds-inside]\nstate = "b1 land"\nwhy = "w"\n' > "$T/.settings/switches.toml"
is "kept inside by the record" "plain $X/b10" "$(at land) $(at b10)"
printf '[builds-inside]\nstate = "all"\n' > "$T/.settings/switches.toml"; is "all kept inside" plain "$(at b2)"
printf '[builds-inside]\nstate = "b5 land"\n' > "$T/.settings/switches.toml"; is "another project's tree kept inside, by the name its settings give" "plain $X/diagram.b6" "$(at diagram.b5) $(at diagram.b6)"
rm "$T/.settings/switches.toml" "$X/.karo-drive-present"; is "no drive" plain "$(at b3)"
rm -r "$X/b10"; is "a link to a drive that is away gives way" plain "$(at b10)"
rm "$T/.settings/knobs.json"; is "no settings" plain "$(at b4)"
# Would catch: two projects' trees of one name given one folder, or a folder of ours renamed, a full rebuild of each (S2896)
named() { build_name "$1"; echo "$BUILD_NAME"; }
is "two projects' b1: two folders" "b1 diagram.b1" "$(named /karo/.worktrees/b1) $(named /diagram/.worktrees/b1)"
is "...and by the laptop's folder" "diagram.b1" "$(named /host-l7r-repo/diagram/.worktrees/b1)"
is "main checkouts and copies: their own names" "karo diagram 532-t9-copy" "$(named /karo) $(named /diagram) $(named /ext/builds/scratch/532-t9-copy)"
[ "$FAILED" = 0 ] && echo "test-karo-gate.24: all passed"
exit "$FAILED"
