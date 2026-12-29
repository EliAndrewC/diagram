# scripts/hooks/lib/tool-command.sh - THE CRATES A COMMAND OF THE TOOLS IS MADE OF, sourced by `tool-source.sh` alone (split from it by
# S1849 at the 1,000-line bar): the crate a subcommand lives in and those it calls (`tools_crate_of`, `tools_paperwork`), every crate
# those build on (`tools_closure`), and the kept build that holds them all as a builder's tree has them (`tools_command_same`).
# Whoever adds a command, or a crate to one, changes this file; which build a call runs is `tool-source.sh`'s (`tools_which`), whose
# `tools_builder_tree`, `tools_same` and `tools_same_kept` the last function here calls.

# tools_paperwork <word>...: TOOLS_OWN, the crates (directories from the tree's root) a karo-gate command line LIVES IN, where it is one of
# the builder's paperwork commands; false for every other. The ruling names them (489 T65): `make decide`, `plan-delta`, `plan-verdict`,
# `process-refs`, `task-time`, `task-withdraw` and `claims-triage` (`tiers` and `help` run unbuilt already, the Makefile's UNBUILT).
# `plan`'s verbs carry the checks crate too, whose spec lint refuses beside them. Not here, so built as before: a landing's and a
# hand-in's reads of the same crates (`plan push`, `process-idents --delta`), `land` and every other check.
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
# - and TOOLS_ALSO, a crate the arm hands a function of its own besides (477 T74): `plan`'s lint is the checks crate's, `gm-review`'s
# and `close-check`'s missing-claims reader the claims crate's, and the crates an area's program calls that its own does not build on
# (S1819: `reviews` stood here as its one crate, so a tree that edited `review_owed` ran a kept build without the edit, as the same code). tests/hooks/test-karo-gate.14.sh
# holds this table to the programs' own sources
tools_crate_of() {
  local c
  TOOLS_ALSO=
  if [ "$1" = karo-rust ]; then TOOLS_CRATE=rust/gate/crates/rustc; return 0; fi
  case $2 in
    plan) TOOLS_ALSO="rust/gate/crates/checks rust/gate/crates/plan_procedure" ;;
    gm-review|close-check) TOOLS_ALSO=rust/gate/crates/claims ;;
    reviews) TOOLS_ALSO="rust/gate/crates/checkpoint rust/gate/crates/review_ledger rust/gate/crates/wait_reply" ;;
    lane|lane-step) TOOLS_ALSO=rust/gate/crates/task ;;
    arbiter|push-checks) TOOLS_ALSO=rust/gate/crates/record ;;
    measure) TOOLS_ALSO=rust/gate/crates/pace ;;
    record|coord) TOOLS_ALSO=rust/gate/crates/spec_files ;;
  esac
  case $2 in
    check) c=checks ;; plan) c=plan ;; record) c=record ;; registry) c=registry ;; pool) c=pool ;; lane|lane-step) c=lane ;;
    cohort|close-check|make-docs|push-gate|push-checks|open-features) c=cohort ;;
    ci|switches|github-token) c=ci ;;
    measure|preflight) c=measure ;;
    arbiter|checks-close) c=arbiter ;;
    reviews|gm-review) c=reviews ;;
    claims|impl-check|tunables|research-backlog) c=claims ;;
    tick|task-*|set-down|phase-read|builder-*|queue|own-split|pool-hold|pool-pause|pool-resume) c=task ;;
    land|backup-push) c=land ;;
    page-session|brief-load|coord|research-claims) c=pages ;;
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
  local d
  TOOLS_OUTSIDE=()
  for d in "${TOOLS_PATHS[@]}"; do
    case ${d#"$1"/} in
      rust/gate/crates/rustc) TOOLS_OUTSIDE+=("$1/scripts/container/sccache.pin") ;;
      rust/browser) TOOLS_OUTSIDE+=("$1/scripts/container/chromium.pin") ;;
      rust/embed) TOOLS_OUTSIDE+=("$1/scripts/container/onnxruntime.pin") ;;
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
    crates+=(rust/gate/crates/cohort rust/gate/crates/claims)
    case $TOOLS_CRATE in */task|*/land) crates+=(rust/gate/crates/lane) ;; esac
    case $3 in push-*) crates+=(rust/gate/crates/checks) ;; esac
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
