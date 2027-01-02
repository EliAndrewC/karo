# scripts/hooks/lib/tool-command.sh - THE CRATES A COMMAND OF THE TOOLS IS MADE OF, sourced by `tool-source.sh` alone (split from it by
# S1849 at the 1,000-line bar): the crate a subcommand lives in and those it calls (`tools_crate_of`, `tools_paperwork`), every crate
# those build on (`tools_closure`), and the kept build that holds them all as a builder's tree has them (`tools_command_same`).
# AND WHAT A BUILDER'S TREE RUNS BY IT (moved here at the same bar, r789): which trees are a builder's (`tools_builder_tree`), whether one
# edited the code of the tool it asks for (`tools_own`, `tools_code_edited`, `tools_spare_build`), and the kept build it is given
# (`tools_kept_any`, `tools_kept_later`, `tools_beside`).
# Whoever adds a command, or a crate to one, changes this file; which build a call runs is `tool-source.sh`'s (`tools_which`), whose
# `tools_same`, `tools_may`, `tools_stamp` and their like the functions here call.

# tools_paperwork <word>...: TOOLS_OWN, the crates (directories from the tree's root) a karo-gate command line LIVES IN, where it is one of
# the builder's paperwork commands; false for every other. The ruling names them (489 T65): `make decide`, `plan-delta`, `plan-verdict`,
# `process-refs`, `task-time`, `task-withdraw` and `claims-triage` (`tiers` and `help` run unbuilt already, the Makefile's UNBUILT).
# `plan`'s verbs carry the checks crate too, whose spec lint refuses beside them. Not here, so built as before: a landing's and a
# hand-in's reads of the same crates (`plan push`, `process-idents --delta`), `land` and every other check.
declare -F engine_by_bin > /dev/null || . "${BASH_SOURCE[0]%/*}/engines.sh"

tools_paperwork() {
  local c
  case "${1:-} ${2:-}" in
    "plan decide"|"plan delta"|"plan record"|"plan record-task"|"plan record-blocks"|"plan arbiter-accept") c="plan checks" ;;
    "check process-idents") [ "${3:-}" = --refs ] || return 1; c="checks process_checks" ;;  # its code is the second's (499 T91)
    "measure task-time") c="measure measure_time measure_where" ;;
    "task-withdraw "*) c=task ;;
    "claims --root") [ "${4:-}" = triage ] || return 1; c=claims ;;
    *) return 1 ;;
  esac
  TOOLS_OWN=(); for c in $c; do TOOLS_OWN+=("rust/gate/crates/$c"); done
}

# tools_crate_of <bin> <subcommand>: TOOLS_CRATE, the directory (from the tree's root) of the crate that runs <subcommand> - the
# crate `rust/gate/src/lib.rs`'s `cli` hands it to; `karo-rust` is the rustc crate's; an unnamed one, the binary's own `rust/gate/src`
# - and TOOLS_ALSO, a crate the arm hands a function of its own besides (477 T74): `plan`'s lint is the checks crate's, and the crates an area's program calls that its own does not build on
# (S1819: `reviews` stood here as its one crate, so a tree that edited `review_owed` ran a kept build without the edit, as the same code). tests/hooks/test-karo-gate.14.sh
# holds this table to the programs' own sources
tools_crate_of() {
  local c
  TOOLS_ALSO=
  if [ "$1" = karo-rust ]; then TOOLS_CRATE=rust/gate/crates/rustc; return 0; fi
  case $2 in
    check) TOOLS_ALSO=rust/gate/crates/process_checks ;;  # handed to the checks' command line, which does not build on it (S3791)
    plan) TOOLS_ALSO="rust/gate/crates/checks rust/gate/crates/process_checks" ;;
    reviews) TOOLS_ALSO="rust/gate/crates/checkpoint rust/gate/crates/review_ledger rust/gate/crates/wait_reply" ;;
    lane|lane-step) TOOLS_ALSO=rust/gate/crates/task ;;
    measure) TOOLS_ALSO="rust/gate/crates/pace rust/gate/crates/process_review rust/gate/crates/split rust/gate/crates/step_times" ;;
    arbiter|push-checks) TOOLS_ALSO=rust/gate/crates/places ;;
  esac
  case $2 in
    check) c=checks ;; plan) c=plan ;; coord) c=spec_files ;; lane|lane-step) c=lane ;;
    cohort|close-check|make-docs|push-gate|push-checks|open-features) c=cohort ;;
    ci|switches|github-token) c=ci ;;
    measure|preflight) c=measure ;;
    arbiter|checks-close) c=arbiter ;;
    reviews|gm-review) c=reviews ;;
    tick|task-*|set-down|phase-read|builder-*|queue|own-split|pool-hold|pool-pause|pool-resume) c=task ;;
    land|backup-push) c=land ;;
    claim|patch) c=author ;;
    stamp|delta|lock|own-make|state) c=tree ;;
    log|escape|json-field|content-ids) c=core ;;
    *) TOOLS_CRATE=rust/gate/src; return 0 ;;
  esac
  TOOLS_CRATE=rust/gate/crates/$c
}

# tools_closure <tree> <crate>...: TOOLS_PATHS, the absolute directories of each <crate> (a directory from the tree's root; one with
# no manifest of its own whose parent has one, `rust/gate/src`, is its parent's package) and of every crate it builds on, read from the `path =` of each
# manifest's `[dependencies]`, `[build-dependencies]` and target tables, transitively (477 T74: a reader change in core, tree or the
# guard's shared crate is the command's too). Dev-dependencies are left out: they are not in the binary. One awk, no cargo: the walk
# costs one process's start (8.5 ms a call, as an empty awk's, 20 calls, 2026-12-07), so `tools_behind` asks it once a build and HEAD.
tools_closure() {
  local tree=$1 c
  shift
  local roots=()
  for c in "$@"; do
    if [ ! -e "$tree/$c/Cargo.toml" ] && [ -e "$tree/${c%/*}/Cargo.toml" ]; then roots+=("${c%/*}"); else roots+=("$c"); fi
  done
  # ANOTHER PROJECT names a crate of the tools once, in its workspace's table and by its full path in the running build's `source/` (S2833)
  mapfile -t TOOLS_PATHS < <(awk -v root="$tree" '
    function norm(p,   n, a, i, k, o, s) {
      n = split(p, a, "/"); k = 0
      for (i = 1; i <= n; i++) {
        if (a[i] == "" || a[i] == ".") continue
        if (a[i] == "..") { if (k > 0) k--; continue }
        o[++k] = a[i]
      }
      s = ""; for (i = 1; i <= k; i++) s = s "/" o[i]
      return s
    }
    function quoted(l) { sub(/^.*path *= *"/, "", l); sub(/".*$/, "", l); return l }
    function under(d, p) { return norm(p ~ /^\// ? p : d "/" p) }
    BEGIN {
      while ((getline l < (root "/rust/Cargo.toml")) > 0) {
        if (l ~ /^\[/) { shared = (l ~ /^\[workspace\.dependencies\]/); continue }
        if (shared && match(l, /[ {,]path *= *"[^"]*"/)) { n = l; sub(/[ =.].*$/, "", n); at[n] = under(root "/rust", quoted(substr(l, RSTART, RLENGTH))) }
      }
      for (i = 1; i < ARGC; i++) q[++t] = norm(root "/" ARGV[i])
      while (h < t) {
        d = q[++h]; if (d in seen) continue
        seen[d] = 1; print d; m = d "/Cargo.toml"; dep = 0
        while ((getline l < m) > 0) {
          if (l ~ /^\[/) { dep = (l ~ /^\[(target\..*\.)?(build-)?dependencies(\.[^]]*)?\]/); continue }
          if (dep && match(l, /(^|[ {,])path *= *"[^"]*"/)) {
            q[++t] = under(d, quoted(substr(l, RSTART, RLENGTH)))
          } else if (dep && index(d, root "/") == 1 && l ~ /workspace *= *true/) { n = l; sub(/[ =.].*$/, "", n); if (n in at) q[++t] = at[n] }
        }
        close(m)
      }
    }' "${roots[@]}")
}

# tools_outside <tree>: TOOLS_OUTSIDE, the absolute paths of the files that the crates in TOOLS_PATHS (`tools_closure`, asked before) compile
# in from outside every crate of theirs. THE ONE TABLE of them (S1845): the store's key, the compare of a command's paths and an area's
# program read it; the launchers' own lists, written out so that no call sources this file for them, are held to it by
# test-karo-gate.13.sh, which also reads every `include_str!` of the real tree against it. WHY: karo_gate_rustc took in `sccache.pin`
# (S1527) and no list was told: the store refused 245 builds of karo-gate and karo-rust from 2026-12-25T21:21Z to 2026-12-26T04:54Z
# as `unkeyed`, so no tree was served one, and an edit of the pin alone left the binary there was running
tools_outside() {
  local d i
  TOOLS_OUTSIDE=()
  kept_all "$1"
  for d in "${TOOLS_PATHS[@]}"; do
    # a kept program's files from beside its folder, as its row names them (its pin)
    for i in "${!KEPT_FOLDERS[@]}"; do
      [ "${d#"$1"/}" != "${KEPT_FOLDERS[i]}" ] || ! kept_by_bin "${KEPT_BINS[i]}" "$1" || for i in "${KEPT_PATHS[@]:1}"; do TOOLS_OUTSIDE+=("$1/$i"); done
    done
    case ${d#"$1"/} in
      rust/guard/shared/project) TOOLS_OUTSIDE+=("$1/.settings/project/built-in.toml") ;;
      rust/gate/crates/cohort) TOOLS_OUTSIDE+=("$1/.settings/project/push.toml") ;;
      rust/gate/crates/rustc) TOOLS_OUTSIDE+=("$1/scripts/container/sccache.pin" "$1/scripts/hooks/lib/rustc-gives-way.sh") ;;
    esac
  done
}

# tools_command_paths <tree> <bin> <subcommand>: TOOLS_PATHS, every path whose edit can change what <bin> <subcommand> does (489 T64),
# false where a crate among them has no manifest to walk. `tools_crate_of` names the crate the dispatch hands the subcommand to; a
# verdict on a builder's edit must come from the code it judges (451 T41), so the rest the gate runs for it is added here: the dispatch
# itself, the cohort and claims crates (the state rule's close check, handed in on every call), the lane crate for a task, tick or land
# command (`task_verb`, `land_or_hand_in`), and the checks `push-checks` runs. Beside them the workspace's files, and the
# files those crates compile in from outside (`tools_outside`).
tools_command_paths() {
  local tree=$1 d crates=()
  tools_crate_of "$2" "$3"
  crates=("$TOOLS_CRATE" $TOOLS_ALSO)
  if [ "$2" = karo-gate ]; then
    crates+=(rust/gate/crates/cohort)
    case $TOOLS_CRATE in */task|*/land) crates+=(rust/gate/crates/lane) ;; esac
    case $3 in push-*) crates+=(rust/gate/crates/checks rust/gate/crates/process_checks) ;; esac
  fi
  tools_closure "$tree" "${crates[@]}"
  for d in "${TOOLS_PATHS[@]}"; do [ -e "$d/Cargo.toml" ] || return 1; done
  tools_outside "$tree"
  [ "$2" = karo-gate ] && TOOLS_PATHS+=("$tree/rust/gate/src" "$tree/rust/gate/Cargo.toml")
  TOOLS_PATHS+=("${TOOLS_OUTSIDE[@]}" "$tree/rust/Cargo.toml" "$tree/rust/Cargo.lock" "$tree/.cargo/config.toml")
}

# tools_command_same <tree> <bin> <subcommand> <stamp dir> [kept]: TOOLS_BIN, a kept build's <bin> that holds a BUILDER'S tree's own
# `tools_command_paths` - the same code for this command, whatever other crate the tree edited; `kept` asks the match made before alone.
# WHY (489 T64): the whole of rust/gate and rust/guard was compared, so one edit anywhere rebuilt the tool for every command - 23
# builds, 1,857 s, and 1,024 s of slot wait in 18.3 h with a kept build that held the command's crates, `make decide` 8 of them
# (`docs/process/TOOL_BUILD_SHARED_BY_CONTENT/measurements/2026-12-18/489-t62-tool-builds/results.md`, row B). The stamp is a crate's, named `.tools-closure.*`:
# `tools_prune` pins the builds of `.tools-same.*` alone, and one stamp a command would pin many; a build so removed is looked for again.
tools_command_same() {
  local tree=$1 bin=$2 stamp
  tools_builder_tree "$tree" && tools_command_paths "$tree" "$bin" "$3" || { TOOLS_BIN=; return 1; }
  stamp=$4/.tools-closure.$bin.${TOOLS_CRATE##*/}${TOOLS_ALSO:+-${TOOLS_ALSO##*/}}
  case $3 in push-*) stamp=$stamp-push ;; esac
  if [ -n "${5:-}" ]; then tools_same_kept "$tree" "$bin" "$stamp" "${TOOLS_PATHS[@]}"
  else tools_same "$tree" "$bin" "$stamp" "${TOOLS_PATHS[@]}"; fi
}

# tools_own <name> [<word>...]: TOOLS_OWN_IN, the pathspecs of the tool's OWN code for the command <word>...: the crate that runs it
# (`tools_crate_of`), those named for it (`task_brief` for task) and the dispatch; for karo-guard a named guard's own files, else its crates.
# Tests left out. Every other crate it is built from - core, rust/guard/shared - is one it only builds on.
tools_own() {
  case $1:${2:-} in
    karo-guard:--only) TOOLS_OWN_IN=("rust/guard/*/guards/${3//-/_}*") ;;
    karo-guard:messages|karo-guard:deps|karo-guard:trace|karo-guard:suites) TOOLS_OWN_IN=(rust/guard/src) ;;  # the suites' runner asks these over any guard
    karo-guard:*) TOOLS_OWN_IN=(rust/guard ':(exclude)rust/guard/shared') ;;
    *) if engine_by_bin "$1" "${TOOLS_OWN_TREE:-}"; then TOOLS_OWN_IN=("$ENGINE_FOLDER")  # an engine, asked by a suite alone (`suite_kept`)
      elif kept_by_bin "$1" "${TOOLS_OWN_TREE:-}"; then TOOLS_OWN_IN=("${KEPT_PATHS[0]}")
      else tools_crate_of "$1" "${2:-}"; TOOLS_OWN_IN=("$TOOLS_CRATE" "${TOOLS_CRATE}_*" $TOOLS_ALSO)
      [ "$1" = karo-rust ] || TOOLS_OWN_IN+=(rust/gate/src rust/gate/programs)
      fi ;;
  esac
  [[ $1 != karo-*-* ]] || ! tools_side_paths "$1" || TOOLS_OWN_IN=("${SIDE_PATHS[@]}")
  TOOLS_OWN_IN+=(':(exclude)*tests*' ':(exclude)*.md')
}

# tools_area_own <tree> <area> [<word>...]: TOOLS_OWN_IN, the pathspecs of the code that `karo-gate-<area>` alone is of: its program, the
# crates of its name, those the command <word>... is named for (`tools_crate_of`), and each crate no other area's program is built from. Any
# other gate crate is a library it shares (`task_brief` to the lane's program), which its own tests and promotion try. WHY (S2889): an edit of any gate crate
# passed for one of all seven programs, so `make designate` built the lane's for a change of the task program's.
# PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built
tools_area_own() {
  local tree=$1 area=$2 p others=() shared=()
  shift 2
  for p in "$tree"/rust/gate/programs/*/Cargo.toml; do
    p=${p%/Cargo.toml}; case ${p##*/} in "$area"|common) ;; *) others+=("${p#"$tree"/}") ;; esac
  done
  if [ "${#others[@]}" -gt 0 ]; then tools_closure "$tree" "${others[@]}"; shared=("${TOOLS_PATHS[@]}"); fi
  tools_closure "$tree" "rust/gate/programs/$area"
  tools_crate_of karo-gate "${1:-}"
  TOOLS_OWN_IN=("rust/gate/programs/$area" "rust/gate/crates/$area" "rust/gate/crates/${area}_*" $TOOLS_ALSO)
  [ "$TOOLS_CRATE" = rust/gate/src ] || TOOLS_OWN_IN+=("$TOOLS_CRATE" "${TOOLS_CRATE}_*")
  for p in "${TOOLS_PATHS[@]}"; do
    case $p/ in "$tree"/rust/gate/crates/*) [[ " ${shared[*]} " == *" $p "* ]] || TOOLS_OWN_IN+=("${p#"$tree"/}") ;; esac
  done
  TOOLS_OWN_IN+=(':(exclude)rust/gate/crates/core' ':(exclude)*tests*' ':(exclude)*.md')
}

# tools_code_edited <tree> <name> [<area> [<word>...]]: true where <tree> holds work of its own under the code of the tool <name> as a whole, whatever command is
# asked: an uncommitted edit, or a commit on neither staging nor develop. The libraries it is only built from (the gate's core crate,
# rust/guard/shared), tests and `.md` files are none of it. True for the drawing programs, which the tree that runs them builds.
# `typed-gate` is any program KARO_GATE_OWN_BUILD can build, for a hook that sees the setting and not which.
# With an <area> and the command's <word>s it is asked of that area's program alone (`tools_area_own`)
tools_code_edited() {
  local in=()
  case $2:${3:-} in
    karo-gate:?*) tools_area_own "$1" "${@:3}"; tools_own_work "$1" "${TOOLS_OWN_IN[@]}"; return ;;
  esac
  case $2 in
    karo-guard) in=(rust/guard ':(exclude)rust/guard/shared') ;;
    karo-rust) in=(rust/gate/crates/comments rust/gate/crates/tree rust/gate/crates/rustc rust/gate/crates/rustc_base rust/gate/crates/memory) ;;
    karo-gate|karo-gate-*) in=(rust/gate ':(exclude)rust/gate/crates/core') ;;
    typed-gate) kept_all "$1"; in=(rust/gate "${KEPT_FOLDERS[@]}" ':(exclude)rust/gate/crates/core') ;;
    *) tools_side_paths "$2" "$1" && in=("${SIDE_PATHS[@]}") || return 0 ;;
  esac
  tools_own_work "$1" "${in[@]}" ':(exclude)*tests*' ':(exclude)*.md'
}

# tools_spare_build <tree> <name> [<area> [<word>...]]: true where a build of <name> in <tree> is one no builder is to make: a builder's tree that has not changed
# the tool's code (the GM, 2026-12-25: "Unless we are modifying the code for a tool itself, we do not rebuild the tool in a builder").
# The launchers then take a kept build whatever the call asks, and a build made all the same is counted (`make tool-builds`).
# PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built
tools_spare_build() { tools_builder_tree "$1" && ! tools_code_edited "$@"; }

# tools_unchanged_why <why no kept build ran>: the `kept_why` of a build `tools_spare_build` names, with the reason its builder gave
# (OWN_BUILD_OK), or else TOOLS_NOT_YET, why there was no kept build to take (`tools_kept_later`). `make tool-builds` counts one with a
# reason apart, and the coordinator's watchdog says only one with none.
# PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built
tools_unchanged_why() {
  # ESCAPE RECORDED ELSEWHERE: OWN_BUILD_OK
  local reason=${OWN_BUILD_OK:-}
  [ -n "${reason//[[:space:]]/}" ] || reason=${TOOLS_NOT_YET:-}
  reason=${reason//[[:cntrl:]]/ }
  if [ -n "${reason// /}" ]; then printf '%s (tool unchanged, built for: %s)\n' "$1" "$reason"; else printf '%s (tool unchanged)\n' "$1"; fi
}

# tools_typed_spare <directory> typed-gate|karo-guard: `tools_spare_build` for the tree <directory> stands in: the hook's question about a
# typed setting (`make-only-hooks`)
tools_typed_spare() {
  local tree
  tree=$(git -C "$1" rev-parse --show-toplevel 2>/dev/null) && [ -n "$tree" ] && tools_spare_build "$tree" "$2"
}

# tools_kept_any <tree> <name> <clone> <word>...: TOOLS_BIN, a kept <name> - karo-gate (its areas' programs too), karo-rust or karo-guard -
# for the command <word>... in a builder's tree, whatever it edited: the kept build nearest HEAD that HEAD holds, else develop's good one.
# WHY (the GM, 2026-12-23: "if we change a shared library that our tools use, then we should not rebuild the tools in the builder ...
# Because if there are bugs, then we will catch them at promotion. ... Unless we are modifying the code for a tool itself, we do not
# rebuild the tool in a builder"): karo-rust alone was built ten times, 39 minutes, in three hours; in the 92 minutes after it stopped the
# other tools were, 9 times, 48 minutes. The change is tried by its crates' own tests.
# WHAT BUILDS: a command the kept build does not know (`tools_unknown`) that the task itself adds, or that `tools_kept_later` finds in no build of develop's.
# What an older copy does miss is a changed rule or a key newly read from the tree; the launcher's line says so under a red.
# PROCESS: HOOK_AND_GUARD_BRANCH.guard_from_develop
tools_kept_any() {
  local tree=$1 name=$2 clone=$3 sha
  TOOLS_NOT_YET=
  tools_builder_tree "$tree" || return 1
  tools_newest "$tree" "$name" "$3" || tools_use "$3" "$name"
  [ -n "$TOOLS_BIN" ] || return 1
  tools_first "${TOOLS_BIN%/*}/commit"; sha=$TOOLS_LINE
  shift 3
  ! tools_unknown "$tree" "$sha" "$name" "$@" || tools_kept_later "$tree" "$name" "$clone" "$@"
}

# tools_kept_later <tree> <name> <clone> <word>...: `tools_kept_any` where the kept build nearest HEAD lacks a command (TOOLS_WORD). A task
# that changed the tool's own code builds: the command may be its own. Any other has the command from its base, so TOOLS_BIN is develop's last
# build where that one has it, its refresh waited for where its tip holds the command and is not built yet. WHY (S2470): three of the six such
# builds of 2026-12-31 and 2027-01-01, 327 of their 452 s, were made while develop's own build of the same command was still to come. TOOLS_NOT_YET, for
# `tools_unchanged_why`: develop's tip lacks the command too (a tree handed out at staging), so no kept build could have spared this one.
# PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built
tools_kept_later() {
  local tree=$1 name=$2 clone=$3 word=$TOOLS_WORD d sha i want
  shift 3
  TOOLS_BIN= TOOLS_BESIDE_WHY="the kept build has no $word"
  ! tools_code_edited "$tree" "$name" "${GATE_AREA:-}" "$@" || return 1
  # PROCESS: GUESS - two waits: a build cut for a newer tip is followed by one that is not cut (`tools_refresh`)
  for i in 1 2 3; do
    tools_develop "$clone"; want=$TOOLS_WANT; tools_run
    # (the tip's by its own folder too: a wait ends as soon as that is kept, a moment before `good` is moved to it (r834))
    for d in "$TOOLS_RUN" "$TOOLS/good" "$TOOLS/good.$want"; do
      tools_first "$d/commit"; sha=$TOOLS_LINE
      [ -n "$sha" ] && tools_kept "$sha" && [ -x "$TOOLS/good.$sha/$name" ] && ! tools_unknown "$tree" "$sha" "$name" "$@" || continue
      TOOLS_BIN=$TOOLS/good.$sha/$name; return 0
    done
    [ -n "$want" ] || return 1
    if tools_unknown "$tree" "$TOOLS_WANT" "$name" "$@"; then TOOLS_NOT_YET="develop has no $word yet"; return 1; fi
    ! tools_kept "$want" || continue  # kept since the look above
    [ "$i" != 3 ] && [ -z "${HOOK:-}" ] && tools_develop_owed || return 1
    tools_develop_built "$clone" "$tree"
  done
}

# tools_unknown <tree> <sha> <name> <word>...: true where the command, its subcommand or a flag among <word>... is named in the tool's OWN
# code (`tools_own`) as <tree> holds it and not in commit <sha>'s: a build of <sha> would only answer a usage refusal. TOOLS_WORD, that
# word, quoted. A word that neither holds is the caller's mistake, for the kept build to refuse. Asked with git's own GIT_DIR dropped: in a
# merge driver it names the repository merging, which has no commit <sha>, so the kept build read as lacking `land` and no driver ran (r777)
# WITH NO <word> the whole gate is asked for (a print-fresh call, as of a suite naming its gate): every program's VERBS as <tree> holds them.
# WHY (S3741): the nearest kept gate was a minute older than the commit that brought `sync-plan`, and test-sync-with-main.sh, naming it,
# read 133 red. A new subcommand or flag of a verb it has is not seen so.
tools_unknown() {
  local tree=$1 sha=$2 name=$3 w n=0 words=() has
  shift 3
  tools_own "$name" "$@"
  for w in "$@"; do
    n=$((n + 1))
    case $w in --*) ;; *[!a-z-]*|'') continue ;; *) [ "$n" -le 2 ] || continue ;; esac
    words+=(-e "\"${w%%=*}\"")
  done
  if [ "$#" -eq 0 ] && [ "$name" = karo-gate ]; then
    for w in $(awk '/const VERBS/ { f = 1 } f { print } /\];/ { f = 0 }' "$tree"/rust/gate/programs/*/src/lib.rs 2>/dev/null | grep -oE '"[a-z][a-z-]*"'); do
      words+=(-e "$w")
    done
  fi
  [ "${#words[@]}" -gt 0 ] || return 1
  # the words that <sha> holds, all in one git process: a grep for each took 0.05 s, three a `make rust-test` (S3235)
  has=$(env -u GIT_DIR -u GIT_WORK_TREE -u GIT_INDEX_FILE KARO_TEST_DEP_LOG= git -C "$tree" grep -ohF "${words[@]}" "$sha" -- "${TOOLS_OWN_IN[@]}" ':(exclude)*.toml' 2>/dev/null)
  for TOOLS_WORD in "${words[@]}"; do
    [ "$TOOLS_WORD" != -e ] || continue
    case $'\n'$has$'\n' in *$'\n'"$TOOLS_WORD"$'\n'*) continue ;; esac
    env -u GIT_DIR -u GIT_WORK_TREE -u GIT_INDEX_FILE KARO_TEST_DEP_LOG= git -C "$tree" grep -qF --untracked -e "$TOOLS_WORD" -- "${TOOLS_OWN_IN[@]}" ':(exclude)*.toml' 2>/dev/null && return 0
  done
  return 1
}

# tools_beside_kept <tree> <name> <stamp> <own path>...: TOOLS_BIN, the <name> of the kept build `tools_beside` matched before, true while that build
# stands, the tree's HEAD is the one matched and no <own path> is newer than the stamp: one `git rev-parse` and one `find` a call;
# TOOLS_OLDER as `tools_beside` set it (the stamp's third line).
tools_beside_kept() {
  local tree=$1 name=$2 stamp=$3 sha= head=
  shift 3
  TOOLS_BIN= TOOLS_OLDER=
  [ -r "$stamp" ] && { read -r sha; read -r head; read -r TOOLS_OLDER; } < "$stamp"
  [ -n "$sha" ] && [ -x "$TOOLS/good.$sha/$name" ] && [ "$(git -C "$tree" rev-parse HEAD 2>/dev/null)" = "$head" ] \
    && ! _tools_moved "$tree" "$stamp" "$@" || return 1
  TOOLS_BIN=$TOOLS/good.$sha/$name
}

# tools_beside <tree> <name> <stamp> <own path>... -- <built-on path>...: TOOLS_BIN, the kept <name> of the commit a BUILDER'S
# tree stands on, where the tree edited only crates the command builds on (489 T66, T65; ruling `ask:t65-t66-kept-tool-build`,
# 2026-12-19). Its <own path>s - for karo-rust the rustc, rustc_base, memory, core and tree crates, for a paperwork command `tools_paperwork`'s, and for both
# the workspace's files, the program's own flags and versions - are HEAD's,
# uncommitted and untracked files included; HEAD is a commit of develop or of staging; and a kept build's commit holds HEAD's <own path>s and
# <built-on path>s alike. WHY: 56 builds, 2,871 s and 2,496 s of slot wait in 18.3 h, of a program whose checks compile the edit anyway
# (`docs/process/TOOL_BUILD_SHARED_BY_CONTENT/measurements/2026-12-18/489-t62-tool-builds/results.md`, row E; the paperwork commands row D, 33 builds, 2,879 s). A BUILDER'S TREE
# ALONE (`tools_builder_tree`): every other runs develop's (`tools_which`). karo-rust's
# stamp is named `.tools-same.*`, so `tools_prune` keeps the build it names; a paperwork command's `.tools-closure.*`, one a crate, pins none.
# AN OLDER DEVELOP BUILD OF THE SAME OWN CODE (499 T78): where no kept build holds HEAD's built-on paths too, the newest kept build of
# a commit HEAD descends from whose <own path>s equal HEAD's runs, and TOOLS_OLDER says so for the launcher's line. WHY: of 29 builds
# of rows D and E left in the day to 2026-12-20T22:29Z, 16 (2,513 s, 1,062 s waiting) stood on a develop commit the shared build had
# skipped, develop having moved on first, and 10 (1,171 s, 857 s) began 64 to 1,272 s before HEAD's own was made
# (`docs/process/TOOL_BUILD_SHARED_BY_CONTENT/measurements/2026-12-20/497-t17-kept-tool-build-day/results.md`). Within the ruling's bound, the own crate judged by
# its own code: the builder's edits of the built-on crates already differ from every kept build, so an older commit's differ only by
# develop's own moves between it and HEAD. Never a newer one's, whose moves HEAD lacks.
# STAGING'S COMMITS COUNT TOO (516 T26): builders' trees are handed out at staging's tip, which develop does not hold, so none of them
# passed the ask for a commit of develop, and `make decide` in a tree that had edited nothing stood in line to build the gate. HEAD holds
# the kept build's commit either way, and the command's own crates are still judged by their own code.
# WHY IT FOUND NONE (499 T84): TOOLS_BESIDE_WHY names the ask that failed - `no task branch` (no builder's tree), `HEAD off develop and staging`, `stamp unwritable`,
# `own paths edited` (HEAD's <own path>s edited, uncommitted or untracked) or `no kept build held HEAD's paths` (none of the kept
# builds standing, pinned or not, holds them: one pruned or never kept) - and the launcher puts it on the build's Phase line as
# `kept_why`, which `make tool-builds` classes by. WHY: 25 of 2026-12-19/20's 33 such builds (D 9, 1,529 s; E 16, 2,063 s) built
# though the build log held a kept build of their HEAD among the newest 8, and no log said which of these asks had failed.
tools_beside() {
  local tree=$1 name=$2 stamp=$3 new=$3.new.$BASHPID own=() sha head
  shift 3
  while [ "$1" != -- ]; do own+=("$1"); shift; done
  shift
  TOOLS_BIN= TOOLS_OLDER= TOOLS_BESIDE_WHY="no task branch"
  tools_builder_tree "$tree" || return 1
  TOOLS_BESIDE_WHY="HEAD off develop and staging"; branch_names "$tree"
  head=$(git -C "$tree" rev-parse HEAD 2>/dev/null) && { git -C "$tree" merge-base --is-ancestor HEAD "refs/heads/$BRANCH_DEVELOP" 2>/dev/null \
    || git -C "$tree" merge-base --is-ancestor HEAD "refs/heads/$BRANCH_STAGING" 2>/dev/null; } || return 1
  # the stamp's time is taken BEFORE the compare, so an edit made during it is newer than the stamp
  TOOLS_BESIDE_WHY="stamp unwritable"
  mkdir -p "${stamp%/*}" 2>/dev/null && : > "$new" 2>/dev/null || return 1
  TOOLS_BESIDE_WHY="own paths edited"
  if tools_unedited "$tree" HEAD "${own[@]}"; then
    TOOLS_BESIDE_WHY="no kept build held HEAD's paths"
    tools_may "$tree" "$name" "$TOOLS/good.$head" "" "${own[@]}" "$@"
    for sha in "${TOOLS_MAY[@]}"; do
      git -C "$tree" diff --quiet "$sha" HEAD -- "${own[@]}" "$@" 2>/dev/null && { tools_beside_take "$sha" "$head"; return 0; }
    done
    tools_may "$tree" "$name" "$TOOLS/good.$head" "" "${own[@]}"
    for sha in "${TOOLS_MAY[@]}"; do
      [ "$sha" != "$head" ] && git -C "$tree" merge-base --is-ancestor "$sha" HEAD 2>/dev/null \
        && tools_quiet "$tree" "$TOOLS/good.$sha/compiled" "$sha" HEAD "${own[@]}" || continue
      TOOLS_OLDER=$head; tools_beside_take "$sha" "$head" "$head"; return 0
    done
  fi
  rm -f "$new" "$stamp"
  return 1
}

# tools_beside_take <sha> <head> [<older>]: `tools_beside`'s answer - the stamp names the kept build, the HEAD it was matched at and,
# for an older commit's build, that HEAD again
tools_beside_take() {
  tools_stamp "$1" "$2" "${3:-}"
  TOOLS_BIN=$TOOLS/good.$1/$name
}
