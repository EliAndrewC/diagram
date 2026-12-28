#!/bin/bash
# <script> <tag>: the programs one run of a stub make starts, and the processor seconds it takes
W=/tmp/standalone-s2361-cnt; L=/tmp/standalone-s2361-$2.list; : > $L
if [ -n "${COUNT:-}" ]; then
for c in git find flock cat mkdir touch rm date sha256sum cut sed tr sort awk grep env ln tail tee setsid readlink; do
  printf '#!/bin/sh\necho "%s $*" >> %s\nexec %s "$@"\n' $c $L $(type -P $c) > $W/$c; chmod +x $W/$c; done
P=$W:; fi
export PATH=/tmp/standalone-s2361-stub:${P:-}$PATH
export L7R_LAST_RUN_AGAIN=1
cd /diagram/.worktrees/b14
for i in $(seq ${N:-1}); do bash "$1" builder-checks CRATE=rust/guard/builders ONLY=$2$i > /dev/null; done
