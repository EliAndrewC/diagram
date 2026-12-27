#!/bin/bash
# What it costs, and what it gives, to compile without `-C incremental=`, the wrapper taking it out: a low library's text edited, then back,
# three times over, and all that stands on it compiled. Run: kept-state.sh <checkout> <scratch> <keep|strip> <target name>
K=$1 D=$2 M=$3 T=$4; mkdir -p "$D"
W=$D/wrap-$M.sh
{ echo '#!/bin/bash'; echo 'a=("$@")'
  [ "$M" = strip ] && echo 'a=(); was=; for x; do if [ "$was" = -C ] && [[ $x == incremental=* ]]; then unset "a[-1]"; else a+=("$x"); fi; was=$x; done'
  echo "exec \"\${a[@]}\" --remap-path-prefix=$K=. --remap-path-prefix=$D/$T=./target"; } > "$W"; chmod +x "$W"
export RUSTC_WRAPPER=$W CARGO_TARGET_DIR=$D/$T; cd "$K/rust" || exit 1
F=guard/shared/records/src/lib.rs
b() { TIMEFORMAT="$M $1: %U+%S s processor, %R s"; time cargo build --offline --quiet --lib --examples -p l7r_records -p l7r_check_rounds -p l7r_hooks -p l7r_event_log -p l7r_queue; }
sums() { (cd "$D/$T/debug/deps" && sha256sum libl7r_*.rmeta | cut -c1-10 | tr '\n' ' '); echo; }
b first; one=$(sums); cp "$F" "$D/kept-$M"
for i in 1 2 3; do printf '\npub fn trial_only() -> u8 {\n    %s\n}\n' $i >> "$F"; b edit; cp "$D/kept-$M" "$F"; b back; [ "$(sums)" = "$one" ] && echo "$M: all libraries as at first" || echo "$M: NOT as at first"; done
du -sh "$D/$T/debug/incremental" 2>/dev/null
