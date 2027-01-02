# scripts/hooks/lib/tool-compile.sh - whether a cargo call compiles a copy of the tools: sourced by the two places that a cargo started outside the
# launchers meets, `scripts/gates/placed/cargo` (by its name, and `make scratch-build`) and `scripts/gates/rustc-placed.sh` (by its full path).
# develop's refresh and the launchers' build in a builder's tree start the account's cargo under a place they hold, and never ask here.
# WHY (S3793): S3677 built an optimized copy by `make scratch-build --profile tool`, 26 minutes and 5,135 processor seconds for 3 code lines. The GM,
# 2027-01-02: "how in God's name do we stop ourselves from then compiling tools in 15 different places".
# REFUSED, wherever the folder is: any compile by the tools' own profile; a program built (build, run, install, rustc) of a package of the tools, or
# of a whole workspace that holds them, optimized or not; and an optimized compile of one (`test --release`), or of a toy crate that names one in
# its manifest. PASSED: a toy crate, `test` and `check` of a part unoptimized.
# NOT SEEN: an `opt-level` set for a test's build, which measures the tests themselves. A cargo by its full path whose caller sets a
# RUSTC_WRAPPER, or one under a KARO_BUILD_SLOT_HELD set by hand, never comes here: the builder-confine guard refuses a script that calls it so, any session's
# (`builder_confine_hooks/own_cargo.rs`, S3797).
# PROCESS: HOOK_AND_GUARD_BRANCH.guard_from_develop

# the packages the tools are made of, another project's own among them
TOOL_PACKAGES='^(karo|l7r_embed|l7r_browser|l7r-embed|l7r-browser)([_-]|$)'

# tool_compile_manifest <folder>: TOOL_MANIFEST, the nearest Cargo.toml at or above it, and TOOL_TEXT, its text; false with none
tool_compile_manifest() {
  local at=$1
  while [ -n "$at" ] && [ ! -f "$at/Cargo.toml" ]; do at=${at%/*}; done
  [ -n "$at" ] || return 1
  TOOL_MANIFEST=$at/Cargo.toml TOOL_TEXT=$'\n'$(< "$at/Cargo.toml")
}

# tool_compile_why <folder> <cargo's word>...: true where that call, made there, compiles a copy of the tools; TOOL_WHY says what of it
tool_compile_why() {
  local at=$1 w take= verb= profile=dev whole= manifest= packages=() p
  shift; TOOL_WHY=
  for w; do
    case $take in
      '') ;;
      package) packages+=("$w"); take=; continue ;;
      profile) profile=$w; take=; continue ;;
      manifest) manifest=$w; take=; continue ;;
      *) take=; continue ;;
    esac
    case $w in
      --) break ;;
      -p | --package) take=package ;;
      --package=*) packages+=("${w#*=}") ;;
      --profile) take=profile ;;
      --profile=*) profile=${w#*=} ;;
      --release) profile=release ;;
      --manifest-path) take=manifest ;;
      --manifest-path=*) manifest=${w#*=} ;;
      --workspace | --all) whole=1 ;;
      -C | -Z | --config | --color | -F | --features | --target | --target-dir | -j | --jobs | --message-format | --bin | --example | --test | --bench | --exclude | --path | --root) take=value ;;
      --* | +*) ;;
      -p*) w=${w#-p}; packages+=("${w#=}") ;;
      -*) [[ ! $w =~ ^-[qv]*r[qv]*$ ]] || profile=release ;;
      *) [ -n "$verb" ] || verb=$w ;;
    esac
  done
  case $verb in
    b | build | r | run | rustc) ;;
    install) [ "$profile" != dev ] || profile=release ;;
    bench) profile=release ;;
    t | test | c | check | clippy | d | doc | rustdoc | fix) [ "$profile" != dev ] && [ "$profile" != test ] || return 1 ;;
    *) return 1 ;;
  esac
  [ "$profile" != tool ] || { TOOL_WHY="the tools' own profile"; return 0; }
  for p in "${packages[@]}"; do
    p=${p##*/}; p=${p##*#}; p=${p%%[@:]*}
    [[ ! $p =~ $TOOL_PACKAGES ]] || { TOOL_WHY="$p, a package of the tools"; return 0; }
  done
  [ "${#packages[@]}" -eq 0 ] || return 1
  case $manifest in '') ;; /*) at=${manifest%/*} ;; */*) at=$at/${manifest%/*} ;; esac
  tool_compile_manifest "$at" || return 1
  if [ -z "$whole" ] && [[ $TOOL_TEXT =~ $'\n'\[package\][^[]*$'\n'name\ *=\ *\"([^\"]+)\" ]]; then
    p=${BASH_REMATCH[1]}
    [[ ! $p =~ $TOOL_PACKAGES ]] || { TOOL_WHY="$p, a package of the tools"; return 0; }
    [ "$profile" != dev ] && [[ $TOOL_TEXT =~ $'\n'(\[dependencies\.)?\"?(karo_[a-z_]+) ]] || return 1
    TOOL_WHY="${BASH_REMATCH[2]}, a package of the tools, optimized within $p"; return 0
  fi
  while [[ $TOOL_TEXT != *$'\n[workspace'* ]]; do
    at=${TOOL_MANIFEST%/Cargo.toml}; tool_compile_manifest "${at%/*}" || return 1
  done
  [[ $TOOL_TEXT == *$'\n[profile.tool]'* ]] || return 1
  TOOL_WHY="a whole workspace that holds the tools"
}

# tool_compile_refused <folder> <cargo's word>...: true where that call is refused, said on stderr and kept in `refused-compiles.log` of the tools
tool_compile_refused() {
  tool_compile_why "$@" || return 1
  local at=$1 kept=${KARO_TOOLS_DIR:-${KARO_TOOLS_HOME:-$HOME}/.cache/l7r-tools}; shift
  { mkdir -p "$kept" && printf '%s\t%s\t%s\n' "$(date -u +%FT%TZ)" "$at" "$*" >> "$kept/refused-compiles.log"; } 2>/dev/null
  echo "cargo: refused - this compiles $TOOL_WHY: the tools are compiled for develop alone, by its refresh, wherever the copy stands (\`cargo $*\` in $at).
  To show a gain: count the changed part in its crate's tests, old beside new (make rust-test), and land a \`kept-count\` file with the change: develop's
  refresh then counts its two kept builds, and make kept-counts tells (its form: docs/process/HOOK_AND_GUARD_BRANCH/CLAUDE.md, \`kept_builds_counted\`).
  To run a change of a tool: KARO_GATE_OWN_BUILD=1 or KARO_GUARD_OWN_BUILD=1 in your own tree, unoptimized." >&2
}
