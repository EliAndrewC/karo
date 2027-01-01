#!/usr/bin/env bash
# tool-running.sh [<commit>|newest|back|follow [<clone>]] - THE RUNNING BUILD (F532.T33): which kept build of the tools every project's hooks and
# commands run, said, or moved to another good one: by `make running-build [TO=]`, or by develop's refresh (`follow`).
#
# IT FOLLOWS DEVELOP'S NEWEST GOOD BUILD WHILE THE TOOLS' OWN PROJECT ALONE IS WORKED (S2946): each refresh ends by asking `follow`, which moves
# it where `other` of develop's `.settings/project/projects.toml` is empty. WHY: S2916 reached develop at 3:09 PM ET on 2026-12-29 and
# was in no hook before 3:33, when somebody thought of the command. While another project is worked, only the command moves it (532 plan D14). A STEP BACK HOLDS:
# `back`, or a commit named, writes `running.held`, and nothing follows till `newest` takes that away.
# PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
#
# `running`, beside `good` under TOOLS, is a link to a kept `good.<commit>/`. `good` goes on following develop, whose refresh builds each
# tip; the launchers ask `tools_run` (tool-source.sh) which of the two they run. Until the first move there is no
# `running`, and every call runs `good`, as before this file. A GOOD BUILD is one develop holds, so it passed its promotion; that is kept
# whole, with its scripts; and that still starts. `running.before` is the build it was moved from, which `back` returns to; `tools_prune`
# keeps both. `running.log` has a line a move. The search and browser programs and a project's own follow by `side/running.<name>`, the newest kept one whose
# commit the running build holds; `side/before.<name>`, the one before it, is kept for `back` too.
set -uo pipefail
. "${BASH_SOURCE[0]%/*}/tool-source.sh"; declare -F tools_kept > /dev/null || . "${BASH_SOURCE[0]%/*}/tool-refresh.sh"

# running_good <clone> <commit>: true where that build may run; RUNNING_WHY says what is wrong with it
running_good() {
  local at=$TOOLS/good.$2
  RUNNING_WHY= TOOLS_WHY=; branch_names "$1"
  if ! git -C "$1" merge-base --is-ancestor "$2" "refs/heads/$BRANCH_DEVELOP" 2>/dev/null; then RUNNING_WHY="is not on develop, so it passed no promotion"
  elif ! tools_kept "$2"; then RUNNING_WHY="has no kept build"
  elif [ ! -e "$at/main-checkout" ]; then RUNNING_WHY="was kept without its hooks' scripts"
  else tools_passes "$at" 9>&-; RUNNING_WHY=$TOOLS_WHY; fi
  [ -z "$RUNNING_WHY" ]
}

# running_say <clone>: the build that runs, the newest good one, and the kept ones it may be moved to
running_say() {
  local run new d sha
  branch_names "$1"; tools_run; tools_first "$TOOLS_RUN/commit"; run=$TOOLS_LINE; tools_first "$TOOLS/good/commit"; new=$TOOLS_LINE
  [ -n "$run" ] || { echo "running-build: no build is kept in $TOOLS"; return 1; }
  if [ "$TOOLS_RUN" = "$TOOLS/good" ]; then
    echo "running-build: ${run:0:10}, develop's newest good build; none is named, so it follows develop"
  else
    echo "running-build: $(git -C "$1" log -1 --format='%h of %cI, %s' --abbrev=10 "$run" 2>/dev/null || echo "${run:0:10}")"
    [ "$run" = "$new" ] || echo "newest good build: ${new:0:10}, $(git -C "$1" rev-list --count "$run..$new" 2>/dev/null || echo "?") commits on: make running-build TO=newest"
    tools_first "$TOOLS/running.before/commit"
    [ -z "$TOOLS_LINE" ] || echo "the one before: ${TOOLS_LINE:0:10}: make running-build TO=back"
    if [ -e "$TOOLS/running.held" ]; then
      tools_first "$TOOLS/running.held"; echo "HELD there since $TOOLS_LINE, so no newer build comes into use: make running-build TO=newest ends that"
    elif running_alone "$1"; then echo "it follows develop's newest good build by itself, no other project being worked"
    else echo "another project is worked, so it moves by make running-build TO= alone"; fi
  fi
  while IFS= read -r d; do
    sha=${d%/}; sha=${sha##*/good.}
    [ -e "$d/main-checkout" ] && [ "$sha" != "$run" ] && git -C "$1" merge-base --is-ancestor "$sha" "refs/heads/$BRANCH_DEVELOP" 2>/dev/null \
      && echo "kept: $(git -C "$1" log -1 --format='%h %cI' --abbrev=10 "$sha")"
  done < <(ls -1dt "$TOOLS"/good.*/ 2>/dev/null)
  running_failed
  return 0
}

# running_failed: for each other project a line that says how many of its programs did not build at their last try, and on which build of ours; 0 is said too.
# Its code follows our crates by its own edits, so a change of ours may leave it compiling nothing, its last kept programs going on. A log alone
# said so: from the move on 2026-12-29 no program of /diagram's own compiled, and it took a look to see it (S3095)
# PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
running_failed() {
  local p b on failed
  for p in "$TOOLS"/projects/*/clone; do
    tools_first "$p"; p=$TOOLS_LINE
    branch_names "$p"
    [ -n "$p" ] && git -C "$p" rev-parse -q --verify "refs/heads/$BRANCH_DEVELOP" > /dev/null 2>&1 || continue
    tools_side_of "$p"; tools_side_names "$p" "refs/heads/$BRANCH_DEVELOP"; failed=()
    for b in "${SIDE_NAMES[@]}"; do
      [ -e "$SIDE_AT/failed.$b" ] || continue
      tools_first "$SIDE_AT/failed-base.$b"; on=${TOOLS_LINE:0:10}; failed+=("$b on $on")
    done
    echo "$p: ${#failed[@]} of its programs did not build at their last try${failed[*]:+: $(printf '%s, ' "${failed[@]}")their code there is to follow ours; the last kept ones go on ($SIDE_AT/build.log)}"
  done
}

# running_alone <clone>: true where develop's list of projects names no other one as worked; a list that is missing says nothing, so false
running_alone() { branch_names "$1"; grep -qE '^other[[:space:]]*=[[:space:]]*""' <<< "$(git -C "$1" show "refs/heads/$BRANCH_DEVELOP:.settings/project/projects.toml" 2>/dev/null)"; }

# running_follow <clone>: the running build moved to develop's newest good one, where it is to follow (the header). The sources of the builds that
# are neither it nor the one before go, 100 MB each and a move every few minutes
# PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
running_follow() {
  local d
  [ -e "$TOOLS/running/commit" ] && [ ! -e "$TOOLS/running.held" ] && running_alone "$1" || return 0
  [ ! "$TOOLS/running" -ef "$TOOLS/good" ] || return 0
  running_to "$1" newest follow > /dev/null || return 1
  for d in "$TOOLS"/good.*/source; do
    [ "$d" -ef "$TOOLS/running/source" ] || [ "$d" -ef "$TOOLS/running.before/source" ] || rm -rf "$d"
  done
  tools_first "$TOOLS/running/commit"; echo "running-build: ${TOOLS_LINE:0:10} is in use"
}

# running_link <target> <link>: the link swapped in one rename, so a call never finds none
running_link() { ln -sfn "$1" "$2.new" && mv -T "$2.new" "$2"; }

# running_lanes <clone>: in each other listed project whose lane stands still on a refusal of a build before this one, the lane's runner started
# by this one, which may hold the mend. The gate says which those are (`lane start --mended`); the move waits for none of them. Without it a
# quiet project stood still until somebody started its lane (S3556). A start that failed is asked again at the next move.
# Before that, in each listed project, the agent files and instructions that this build gained are linked (`project-links`, S3421): an agent
# of karo's later than the project ended there at once, `--agent not found`
# PROCESS: DEAD_RUNNER_RESTARTS_ITSELF.refused_batch_is_no_work
# PROCESS: POOL_TREES_KEPT_BUSY.runner_dispatches
running_lanes() {
  local p f own gate=$TOOLS/running/scripts/gates/karo-gate.sh
  own=$(git -C "$1" rev-parse --path-format=absolute --git-common-dir 2>/dev/null)
  while IFS= read -r p; do
    [ -d "$p/.git" ] && ! [ "$p/.git" -ef "$own" ] || continue
    # no descriptor of ours goes along: the runner would hold the move's lock for as long as it lives
    ( for f in /proc/"$BASHPID"/fd/*; do f=${f##*/}; case $f in 0|1|2|255) ;; *) eval "exec $f>&-" ;; esac; done
      cd "$p" && unset CLAUDE_PROJECT_DIR KARO_GATE_TREE KARO_GATE_STARTED MAKEFLAGS MFLAGS MAKELEVEL && export KARO_PROJECT_TREE="$p" KARO_TOOLS_DIR="$TOOLS" || exit
      setsid "$gate" project-links
      [ ! -f .git/karo-lane/lane.jsonl ] || exec setsid "$gate" lane start --mended ) < /dev/null >> "$TOOLS/running-lanes.log" 2>&1 &
  done < <(git -C "$1" show "refs/heads/$BRANCH_DEVELOP:.settings/project/projects.toml" 2>/dev/null | awk -F'"' '/^path[ \t]*=/ { print $2 }')
}

# running_side <clone> <commit>: `side/running.<name>` set beside the build of <commit>
running_side() {
  local b d old
  tools_side_names "$1" "$2"
  for b in "${SIDE_NAMES[@]}"; do
    while IFS= read -r d; do
      d=${d%/}; [ -x "$d/$b" ] && git -C "$1" merge-base --is-ancestor "${d##*.}" "$2" 2>/dev/null || continue
      old=$(readlink "$TOOLS/side/running.$b" 2>/dev/null)
      [ -z "$old" ] || [ "$old" = "${d##*/}" ] || running_link "$old" "$TOOLS/side/before.$b"
      running_link "${d##*/}" "$TOOLS/side/running.$b"; break
    done < <(ls -1dt "$TOOLS/side/$b".*/ 2>/dev/null)
  done
}

# running_source <clone> <commit>: that commit's Rust code, agents and guides in `source/` of its kept build, made beside and renamed whole: another
# project's packages name the tools' crates there, and its agents and guides are links to it (F532.T39). In the build that is named alone, being
# about 100 MB; kept with it while it is kept.
# The files its crates compile in from outside `rust/` (`tools_outside`) are among them: without `.settings/project` no program of /diagram's, its
# guards included, compiled on a running build named after 532 T48 began to read it (2026-12-29 on, S2948)
# PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
running_source() {
  local to=$TOOLS/good.$2 p paths=()
  [ ! -d "$to/source" ] || return 0
  while IFS= read -r p; do paths+=("$p"); done < <(git -C "$1" ls-tree --name-only "$2" -- rust .cargo clippy.toml .claude docs/instructions docs/process .settings/project scripts/container scripts/hooks/lib/rustc-gives-way.sh)
  rm -rf "$to/source.new" && mkdir "$to/source.new" || return 1
  [ -z "${paths[*]}" ] || tools_files "$1" "$2" "$to/source.new" "${paths[@]}" || return 1
  mv -T "$to/source.new" "$to/source"
}

# running_to <clone> <commit|newest|back> [follow]: the running build moved. With `follow` no other project's programs are started on it: none is
# worked, and a call there starts its own (`tools_check`)
running_to() {
  local clone=$1 sha was= p
  case $2 in
    newest) tools_first "$TOOLS/good/commit"; sha=$TOOLS_LINE ;;
    back) tools_first "$TOOLS/running.before/commit"; sha=$TOOLS_LINE ;;
    *) sha=$(git -C "$clone" rev-parse -q --verify "$2^{commit}" 2>/dev/null) ;;
  esac
  [ -n "$sha" ] || { echo "running-build: refused - no build is '$2'; make running-build lists the kept ones" >&2; return 1; }
  running_good "$clone" "$sha" || { echo "running-build: refused - ${sha:0:10} $RUNNING_WHY; make running-build lists the kept ones" >&2; return 1; }
  [ ! -e "$TOOLS/running" ] || { tools_first "$TOOLS/running/commit"; was=$TOOLS_LINE; }
  running_source "$clone" "$sha" || { echo "running-build: refused - the source of ${sha:0:10} could not be kept beside it" >&2; return 1; }
  # before the move, so that a refresh beside it does not move it on
  [ "$2" = newest ] || date -u +%FT%TZ > "$TOOLS/running.held" || return 1
  if [ "$sha" != "$was" ]; then
    printf '%s\n' "$clone" > "$TOOLS/good.$sha/clone"
    [ -z "$was" ] || running_link "good.$was" "$TOOLS/running.before" || return 1
    running_side "$clone" "$sha"
    printf '%s\t%s\t%s\n' "$(date -u +%FT%TZ)" "${was:--}" "$sha" >> "$TOOLS/running.log" || return 1
    # cargo asks a file's time alone: an older build's source, named again, is to read as new to what was compiled since
    find "$TOOLS/good.$sha/source" -type f -exec touch {} +
    # last, so that a move cut short is made whole by the same command again
    running_link "good.$sha" "$TOOLS/running" || return 1
    # every other project's programs are built on that build's source
    [ -n "${3:-}" ] || for p in "$TOOLS"/projects/*/clone; do tools_first "$p"; [ -z "$TOOLS_LINE" ] || ( tools_side_start "$TOOLS_LINE" ); done
    branch_names "$clone"; running_lanes "$clone"
  fi
  [ "$2" != newest ] || rm -f "$TOOLS/running.held"
  running_say "$clone"
}

if [ "${BASH_SOURCE[0]}" = "$0" ]; then
  tools_cargo; tools_at "$TOOLS_REAL"
  # a refresh names the clone whose develop it built: `on` may name another by now, whose develop lacks that build (S3042)
  tools_first "$TOOLS/on"; clone=${2:-$TOOLS_LINE}
  [ -n "$clone" ] || { echo "running-build: no shared tools are kept in $TOOLS" >&2; exit 1; }
  [ -n "${1:-}" ] || { running_say "$clone"; exit; }
  exec 8> "$TOOLS/running.lock"; flock 8
  if [ "$1" = follow ]; then running_follow "$clone"; else running_to "$clone" "$1"; fi
fi
