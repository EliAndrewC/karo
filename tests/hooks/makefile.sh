# makefile.sh - sourced by the guard suites (S1813): the project's Makefile with the pieces it includes, `scripts/make/<subject>.mk`. A
# suite that read or copied the root file alone would find none of the targets that stand in a piece.

# makefile_text ROOT: the Makefile of the tree at ROOT, each include line replaced by its piece, a project's own pieces through its project.mk
# (S2834); a piece that is missing is said and fails
makefile_text() {
  awk -v root="$1/" 'function show(f,  line, r) {
      while ((r = (getline line < f)) > 0) if (sub(/^include [$][(](MAKE|PROJECT)_PARTS[)]/, "", line)) show(root "scripts/make/" line); else print line
      close(f); if (r < 0) { print "makefile_text: no " f > "/dev/stderr"; exit 1 } }
    BEGIN { show(root "Makefile") }' </dev/null
}

# makefile_copy ROOT DIR: ROOT's Makefile and its pieces, copied into the tree at DIR
makefile_copy() { cp "$1/Makefile" "$2/" && mkdir -p "$2/scripts" && cp -r "$1/scripts/make" "$2/scripts/"; }

# project_copy ROOT DIR: what ROOT's project says of itself, `.settings/project/`, copied into the tree at DIR, each program it lists started by
# ROOT's own launcher. A made-up tree without it answers no question of the project's, and a gate takes that for an answer (F532.T92)
project_copy() {
  local gates; gates="$(cd "$1/scripts/gates" && pwd)" || return 1
  mkdir -p "$2/.settings/project" && cp "$1"/.settings/project/*.toml "$2/.settings/project/" && sed -i "s|\"scripts/gates/|\"$gates/|" "$2"/.settings/project/*.toml
}

# names_in_tests ROOT DIR...: the names that the tests are written with (`rust/names-in-tests.toml`), given to the scratch repository at each DIR as its
# project's own. A guard reads the names of the repository it is started in, so a suite whose case rests on a name (a check, a folder) starts
# it in such a one: a repository without the file names nothing, and this tree's own names only what its project has (F532.T49). Every scratch
# repository a guard is started in gets them, whether or not a case is known to rest on a name: a refusal that never fires for want of one
# reads as a call let through (S3316). `layout_world` (layout-world.sh) lays them itself
# PROCESS: FAULT_FIXED_AT_ITS_CAUSE.class_mended
names_in_tests() {
  local d root=$1; shift
  for d in "$@"; do mkdir -p "$d/.settings/project" && cp "$root/rust/names-in-tests.toml" "$d/.settings/project/names.toml" || return 1; done
}
