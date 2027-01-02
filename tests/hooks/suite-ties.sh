# tests/hooks/suite-ties.sh - THE SOURCES OF THE PROGRAMS A GUARD SUITE STARTED (534 T31), sourced by hookrun.sh once a traced suite is green.
# `karo-guard trace` skips a suite while every file it read is unchanged, and a suite that started a program of the tools reads the files that
# program was compiled from.
#
# WHO SAYS WHAT WAS STARTED: the read recorder itself, in each program as it starts (`c-prog`, tests/tooling/_deps_site/karo_file_log.c), whoever
# started it. The launchers said it before, and only on two of their ways to a build: a suite in a builder's tree, or one that starts the
# program by its path (`guard_named`, fresh-gate.sh), was tied to no Rust at all.
#
# WHAT IS LEFT OUT is what that command cannot run, by the crates' own manifests (`tools_closure`), never by a list kept here:
# - karo-gate <verb>: the crates that the program of the verb's area is not built from (`gate_program` in karo-gate.sh);
# - karo-guard --only <guard>: the family crates that guard's own crate is not built on. The shared crates are all held: the dispatch uses them;
# - of what is left, each file that cargo did not compile into the kept build (its `compiled`): a test, a note, a crate only tests use. Each `main.rs` is
#   held, on the list or not: the kept build's leaves out the areas' own. A file new to the programs comes in by a line of one that is on that list.
# Any other command, a verb or guard not found, and a build with no such list hold the whole. Before, every suite that started either program was
# held to both, and 90 of 96 ran again for six lines of `land_filing` (534 T25, 2027-01-01).
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.read_when_green
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.doubt_runs_it

# ties_closure <tree> <crate>...: the crate's directories and the files compiled in from outside them, a line each
ties_closure() {
  declare -F tools_closure > /dev/null || . "$1/scripts/hooks/lib/tool-source.sh"
  tools_closure "$@"; tools_outside "$1"
  printf '%s\n' "${TOOLS_PATHS[@]}" ${TOOLS_OUTSIDE[@]+"${TOOLS_OUTSIDE[@]}"}
}

# ties_of <tree> <program> [<word>...]: the directories and files whose edit can change what that program does with those words
ties_of() {
  local tree=$1 name=$2 d at=() GATE_AREA='' GATE_VERB=''; shift 2
  printf '%s\n' "$tree/rust/Cargo.toml" "$tree/rust/Cargo.lock" "$tree/.cargo/config.toml"
  case $name in
    karo-guard*)
      if [ "${1:-}" = --only ] && [ -n "${2:-}" ]; then
        for d in "$tree"/rust/guard/{,shared/}*/src/guards/"${2//-/_}".rs; do [ ! -e "$d" ] || at+=("${d%/src/guards/*}"); done
      fi
      if [ "${#at[@]}" = 1 ]; then
        printf '%s\n' "$tree/rust/guard/Cargo.toml" "$tree/rust/guard/src" "$tree/rust/guard/shared"; ties_closure "$tree" "${at[0]#"$tree"/}"
      else printf '%s\n' "$tree/rust/guard"; fi
      printf '%s\n' "$tree/.settings/project/built-in.toml" ;;
    karo-gate-*) ties_closure "$tree" "rust/gate/programs/${name#karo-gate-}" ;;
    karo-gate*)
      declare -F gate_program > /dev/null || eval "$(sed -n '/^gate_program() {$/,/^}$/p' "$tree/scripts/gates/karo-gate.sh")"
      gate_program "${1:-}"
      if [ -n "$GATE_AREA" ] && [ -e "$tree/rust/gate/programs/$GATE_AREA/Cargo.toml" ]; then
        printf '%s\n' "$tree/rust/gate/Cargo.toml" "$tree/rust/gate/src"; ties_closure "$tree" "rust/gate/programs/$GATE_AREA"
      else printf '%s\n' "$tree/rust/gate"; ties_closure "$tree" rust/gate; fi ;;
    karo-rust*) ties_closure "$tree" rust/gate/crates/rustc ;;
    *) printf '%s\n' "$tree/rust" ;;
  esac
}

# ties_files <tree> <list>: the paths on stdin, each directory as its files. <list>, cargo's own of what the kept build was compiled from, leaves out every
# file under rust/ that is neither on it nor a manifest, a build script or a `main.rs` (the areas' seven are not on it); `all` is no such list, and a directory is then held whole, its entries too
ties_files() {
  local tree=$1 list=$2 p
  if [ "$list" = all ]; then
    sort -u | while IFS= read -r p; do
      if [ -d "$p" ]; then find "$p" -type d -printf 'c-dir\t%p\n' -o -type f -printf 'c-file\t%p\n'; else printf 'c-file\t%s\n' "$p"; fi
    done | sort -u
    return
  fi
  { sed 's/^/= /'; sed 's/^/+ /' "$list"; (cd "$tree" && find rust \( -name Cargo.toml -o -name build.rs -o -name main.rs \) -printf '+ %p\n'); } |
    awk -v top="$tree/" '{ p = substr($0, 3) }
      /^=/ { if (!(p in on)) { on[p] = 1; if (p !~ /\/rust(\/|$)/ || p ~ /\.(rs|toml|lock)$/) print "c-file\t" p } next }
      { f = top p; if (f in on) { print "c-file\t" f; next }
        for (d = f; sub(/\/[^\/]*$/, "", d) && length(d) >= length(top) - 1;) if (d in on) { print "c-file\t" f; next } }' | sort -u
}

# suite_ties <tree> <the suite's reads> <list>: `c-file` and `c-dir` lines, `<kind><tab><path>`, of the programs the reads say the suite started.
# WHAT WORKS OUT A RECORD IS IN EVERY RECORD, a suite's that started no program too: this file, the runner that calls it and the two it asks. A tie
# found too narrow and mended makes each record anew; without them the suites it had wrongly skipped would be skipped on.
suite_ties() {
  local tree=$1 said
  printf "c-file\t$tree/%s\n" tests/hooks/suite-ties.sh tests/hooks/hookrun.sh scripts/hooks/lib/tool-command.sh scripts/gates/karo-gate.sh
  [ "$(awk -F'\t' '$2 == "c-prog" { print 1; exit }' "$2")" = 1 ] || return 0
  # a guard is asked many times over by other words of the same few programs: each set of roots is worked out once
  awk -F'\t' '$2 == "c-prog" { k = $3 FS $4 ($3 ~ /^karo-guard/ && $4 == "--only" ? FS $5 : ""); if (!(k in on)) { on[k] = 1; print k } }' "$2" |
    { while IFS=$'\t' read -r -a said; do ties_of "$tree" "${said[@]}"; done; } | sort -u | ties_files "$tree" "$3"
}
