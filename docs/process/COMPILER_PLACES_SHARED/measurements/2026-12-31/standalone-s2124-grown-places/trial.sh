#!/bin/bash
# Times how long a second build waits for its first compiler place beside a wide real cargo build that holds every common one, by the shell's broker of <tree>
T=$1 S=$(mktemp -d /ext/builds/scratch/standalone-s2124-XXXX); mkdir -p "$S/slots" "$S/w"; cd "$S/w"
m=; for i in $(seq 16); do mkdir -p c$i/src; m="$m\"c$i\","
 printf '[package]\nname="c%s"\nversion="0.1.0"\nedition="2021"\n' $i > c$i/Cargo.toml
 python3 -c "print('pub trait T{fn g(&self)->u64;}');[print(f'pub fn f{j}(x:u64)->String{{let mut v:Vec<u64>=(0..x).map(|a|a*{j}).collect();v.sort();format!(\"{{:?}}\",v)}}') for j in range(120)]" > c$i/src/lib.rs; done
printf '[workspace]\nresolver="2"\nmembers=[%s]\n' "$m" > Cargo.toml
. "$T/scripts/hooks/lib/build-slot.sh"; . "$T/scripts/hooks/lib/tool-refresh.sh" 2>/dev/null
dir=$S; TOOLS=$S; tools_yielding; export KARO_TOOLS_GIVE_WAY=$S/none
run() { # <name> <cargo word>...
 ( export KARO_BUILD_TOKENS=5 KARO_BUILD_TOKENS_RESERVED=1 KARO_BUILD_TOKENS_EXPRESS=1; n=$1; shift; a=$EPOCHREALTIME
   _build_slot_join "$S/slots" > /dev/null; b=$EPOCHREALTIME
   RUSTC_WRAPPER=$S/rustc-yield CARGO_TARGET_DIR=$S/t-$n ~/.cargo/bin/cargo build --release -q --offline "$@"; c=$EPOCHREALTIME
   rm -f "$BUILD_SLOT_FIFO" "$BUILD_SLOT_FIFO.tick"; wait $BUILD_SLOT_BROKER 2>/dev/null
   python3 -c "print('$n waited %.1f s, built %.1f s'%($b-$a,$c-$b))" ) }
run wide & sleep 4; run small -p c1 & wait; rm -rf "$S"
