#!/usr/bin/env bash
# build-slot-pool.sh - THE TOOL BUILDS' COMPILER TOKENS: how a build joins the machine's token pool, waits for its first token, and grows
# and gives tokens back, and the counts under the memory limit. The second half of `build-slot.sh` beside it, which sources it at its end and is the one file a
# launcher sources; split from it by S1501 at the 1,000-line bar. The slots, the policy's word, the drop and the `Phase` line are there.

# THE TOKEN POOL (477 T707; `rust/gate/crates/rustc/src/rustc/slot/pool.rs`, 477 T700, says why): no slot has a fixed -j since the
# pool, and these builds kept one (`KARO_BUILD_JOBS` 3, `KARO_BUILD_JOBS_SMALL`, `KARO_BUILD_JOBS_CRITICAL` 8), outside the pool's count.
# They build the very karo-rust whose broker joins a cargo to the pool, so the shell keeps its own (`_build_slot_join`): the same
# `token-<i>` files beside the slots, flocked, the same reserve, the same `token-want` waiter, and a jobserver fifo a build named to
# its cargo by `CARGO_MAKEFLAGS` and `MAKEFLAGS`, fed by a broker process (`_build_slot_broker`) - joined with a slot or past the
# ceiling with none; under a holder's mark the holder's own, inherited; `KARO_BUILD_TOKENS=0` cargo's own -j. `build_slot_drop` stops
# the broker, frees every token and puts back what the caller had, so the tool it then execs starts no cargo on the build's fifo.

# THE NINTH TOKEN (497 T96; `slot/pool.rs` says why): `token-quick`, a first token past the eight for a build of the lane's class or a critical one, where every
# other it may start on is held; never grown by. Left untaken at the policy's word `eight` or `places`, at a count set by hand or lowered
# with the memory limit, and unless the sampler's fresh `mem-used` beside the slots is 2,171 MiB or more under the limit.

# THE CRITICAL PATH'S TWO ARE NOT LENT (511 T14; `slot/pool.rs` says why): no build, a critical one either, grows by `token-0` or `token-1`; at the
# policy's word `one` by `token-1` alone, at `all` by both.

# ONE IDLE PLACE IS LENT AS A FIRST (`slot/pool.rs` says why): a long build that waits, the first in line, starts on the critical path's last
# token (`token-1`) once it has seen it idle for `KARO_BUILD_LEND_IDLE` seconds (10; over the file `lend-idle` beside the slots), one
# below it free too, so one is lent at a time and a critical build finds a place at once. Its broker gives it back for a common one free.
# Its back-out: `echo off > ~/.cache/karo-build-slots/lend-idle`.

# _build_slot_join <dir> [critical [gate [tree]]]: THE BUILD JOINS THE TOKEN POOL (477 T707) as `slot/pool.rs`'s `take_first` and `join` join a
# cargo - its first token taken (`token-<from>` on; `from` 0 for a critical build, else past the reserve and the lane's own tokens,
# which a build of the lane's class, `KARO_TOOL_BUILD_SLOT=small`, may take for its first alone, 489 T47), waited for while every
# one is held (a shared lock on each `token-want*` whose tokens it may take held for the wait, `pool.rs`' `WANTS`, said each minute, no ceiling, booked in BUILD_SLOT_T0/T1 as the slot's
# wait; the line names the build, <who> of `build_slot_take`, its caller, since the refreshes write one log, 497 T91), then a fifo `jobserver-<pid>-<n>` made, named to cargo by CARGO_MAKEFLAGS and MAKEFLAGS (CARGO_BUILD_JOBS unset), and its
# broker started. Nothing at `KARO_BUILD_TOKENS=0`; -j 1 on no token where the token files cannot be opened, or on the first token where
# the fifo cannot be made (`jobs.rs`' `ALONE`).
_build_slot_join() {
  local dir=$1 critical=${2:-} asked=${3:-} gate count reserved express from own rc began now wfd wfds=() want fifo me=$BASHPID _BUILD_SLOT_ORPHANS=() common lent ninth full wants after kind was spare busy= left= line0= line1= stood= _BUILD_SLOT_STOOD=
  local _BUILD_SLOT_TICKET= _BUILD_SLOT_TICKET_FD=
  # the wait's notice, a minute (`KARO_BUILD_SLOT_NOTICE`, in microseconds, is a suite's alone)
  # PROCESS: GUESS - `slot.rs`'s notice, a minute
  local notice=${KARO_BUILD_SLOT_NOTICE:-60000000}; local next=$notice
  _build_slot_counts
  [ "$count" -eq 0 ] && return 0
  # no token asked while another build holds the target directory, nor kept where another took its turn first (`_build_slot_busy`)
  rc=1; _build_slot_busy || { _build_slot_first "$dir" "$own" "$from" "$count" "$after" "$ninth" "$kind"; rc=$?; _build_slot_turn || rc=1; }
  if [ "$rc" -eq 1 ]; then
    began=${EPOCHREALTIME/[.,]/}
    _build_slot_waits "${who:-}"
    while :; do
      if _build_slot_busy; then
        busy=1 left=left; _build_slot_line_leave
      else
        # where the settings moved its kind, it stands in that kind's line from its first start on, no token taken between
        busy= was=$kind; _build_slot_counts; [ "$kind" = "$was" ] || _build_slot_line_leave
        _build_slot_line_join
        _build_slot_first "$dir" "$own" "$from" "$count" "$after" "$ninth" "$kind"; rc=$?
        [ "$rc" -eq 1 ] && [ -n "$spare" ] && _build_slot_borrowed "$dir" "$spare" "$kind" "$gate" && rc=0
        _build_slot_turn || rc=1
        [ "$rc" -eq 1 ] || break
      fi
      # kept or compiling elsewhere since: the token's line is left as the slot's is (497 T90)
      if _build_slot_leaves; then _build_slot_line_leave; return 0; fi
      now=${EPOCHREALTIME/[.,]/}
      if [ $((now - began)) -ge "$next" ] && [ -n "$busy" ]; then
        echo "l7r-tools: waiting on another build in $BUILD_SLOT_TARGET, $(((now - began) / 1000000)) s so far; no compiler token is held meanwhile (519 T13): ${who:-}" >&2
        next=$((next + notice))
      elif [ $((now - began)) -ge "$next" ]; then
        echo "l7r-tools: waiting on a compiler token, $(((now - began) / 1000000)) s so far: all $((count - own)) of the $count that it may start on held (477 T707): ${who:-}" >&2
        next=$((next + notice))
        _build_slot_orphans "$dir" "${_BUILD_SLOT_ORPHANS[@]}"
      fi
      sleep "${KARO_BUILD_SLOT_POLL:-0.5}"  # PROCESS: GUESS - half a second between two looks
    done
    _build_slot_line_leave
    # the line it stood in, for its `slot-wait` line (`karo_gate_rustc_base::line` reads it)
    BUILD_SLOT_LINE=$line0,$line1,$began,$left
    [ -n "$BUILD_SLOT_T0" ] || BUILD_SLOT_T0=$(_build_slot_s "$began")
    BUILD_SLOT_T1=$(_build_slot_s "${EPOCHREALTIME/[.,]/}")
  fi
  if [ "$rc" -ne 0 ]; then
    echo "l7r-tools: no compiler token to take (cannot open $dir/token-$from) - this tool build runs at -j 1 (477 T707)" >&2
    _build_slot_set CARGO_BUILD_JOBS 1; return 0
  fi
  BUILD_SLOT_TOKEN=$_BUILD_SLOT_TOKEN
  # the token it started on named beside its start mark (499 T30, `slot/mark.rs`' `token`)
  _build_slot_token_mark "$dir" "$_BUILD_SLOT_TOKEN_NAME" "${4:-}"
  # PROCESS: NONE - a counter naming this shell's next fifo apart from its last, no setting (477 T718)
  _BUILD_SLOT_FIFO_N=$((${_BUILD_SLOT_FIFO_N:-0} + 1))
  fifo=$dir/jobserver-$me-$_BUILD_SLOT_FIFO_N
  rm -f "$fifo" "$fifo.tick" "$fifo.lent"
  # a fifo whose maker is gone (killed, so no drop removed it; the shell's or `pool.rs`' alike, both named by pid) is swept
  local old pid
  for old in "$dir"/jobserver-*; do
    pid=${old##*/jobserver-} pid=${pid%%-*}
    case $pid in ''|*[!0-9]*) continue ;; esac
    [ -d "/proc/$pid" ] || rm -f "$old"
  done
  if ! mkfifo -m 600 "$fifo" "$fifo.tick" 2>/dev/null; then
    rm -f "$fifo" "$fifo.tick"; _build_slot_set CARGO_BUILD_JOBS 1; return 0
  fi
  _build_slot_set CARGO_BUILD_JOBS
  _build_slot_set CARGO_MAKEFLAGS "-j --jobserver-auth=fifo:$fifo"
  _build_slot_set MAKEFLAGS "-j --jobserver-auth=fifo:$fifo"
  # (its output nowhere, so a caller's `$(...)` never waits on it; the slot and the first token stay the launcher's alone; the
  # launcher's pid read before the fork: a background command's words are expanded in the child, where $BASHPID is its own)
  _build_slot_broker "$dir" "$fifo" "$from" "$count" "$me" ${lent:+"$reserved" "$common" "$gate" "$([ "$_BUILD_SLOT_TOKEN_NAME" = "token-${spare:-none}" ] && echo lent)"} < /dev/null > /dev/null 2>&1 &
  BUILD_SLOT_BROKER=$! BUILD_SLOT_FIFO=$fifo
}

# _build_slot_counts: THE SETTINGS READ, AT EACH LOOK OF A WAIT (S1862; `pool.rs`' `now` says why), into `_build_slot_join`'s own names: the counts,
# what the build may start on, its marks and its kind. The run's own variables stand over what is laid beside the tokens.
_build_slot_counts() {
  local reserved0 express0
  count=${KARO_BUILD_TOKENS:-} reserved=${KARO_BUILD_TOKENS_RESERVED:-} express=${KARO_BUILD_TOKENS_EXPRESS:-} gate=$asked
  lent= ninth= spare= wants=(token-want)
  count=${count//[[:space:]]/} reserved=${reserved//[[:space:]]/} express=${express//[[:space:]]/}
  case $count in ''|*[!0-9]*) # PROCESS: COMPILER_PLACES_SHARED.one_pool - a GUESS: the pool's count, `slot/pool.rs`'s `TOKENS_DEFAULT`
    _build_slot_laid "$dir" compiler-places 8; count=$_BUILD_SLOT_LAID ;; esac
  # PROCESS: COMPILER_PLACES_SHARED.critical_first - a GUESS: the reserve, `slot/pool.rs`'s `RESERVED_DEFAULT`
  case $reserved in ''|*[!0-9]*) _build_slot_laid "$dir" critical-places 2 none; reserved=$_BUILD_SLOT_LAID ;; esac
  # PROCESS: COMPILER_PLACES_SHARED.short_builds_apart - the lane's own tokens, `slot/pool.rs`'s `EXPRESS_DEFAULT`
  case $express in ''|*[!0-9]*) _build_slot_laid "$dir" short-places 2 none; express=$_BUILD_SLOT_LAID ;; esac
  [ "$count" -eq 0 ] && return 0
  # the ninth token is a lane build's or a critical one's, at the full count and no hand-set one (`pool.rs`' `ninth_free`)
  full=$count
  reserved0=$reserved express0=$express
  [ -n "${KARO_BUILD_TOKENS:-}" ] || { _build_slot_limit "$dir"; count=$(_build_slot_tokens "$count"); ninth=1; }
  _build_slot_word "$dir"
  [ "$count" -eq "$full" ] && { [ "${KARO_TOOL_BUILD_SLOT:-}" = small ] || [ -n "$critical" ]; } || ninth=
  case $_BUILD_SLOT_WORD in eight|places) ninth= ;; esac
  [ "$reserved" -gt $((count - 1)) ] && reserved=$((count - 1))
  [ "$express" -gt $((count - 1 - reserved)) ] && express=$((count - 1 - reserved))
  from=$((reserved + express)) own=$from common=$((reserved + express))
  _build_slot_lent "$dir" && lent=1
  [ "${KARO_TOOL_BUILD_SLOT:-}" = small ] && wants+=(token-want-lane)
  [ -n "$critical" ] && wants=(token-want token-want-lane token-want-critical)
  [ "${KARO_TOOL_BUILD_SLOT:-}" = small ] && own=$reserved
  [ -n "$critical" ] && from=0 own=0
  # a long build's first waits while a short or critical one waits for its own, where tokens are lent (`pool.rs`' `first_free`),
  # and, but a builder's gate build's own, while a builder's gate build waits for its first (499 T57)
  [ -n "$lent" ] || gate=
  after=; [ -n "$lent" ] && [ "${#wants[@]}" -eq 1 ] && after=token-want-lane
  [ -n "$after" ] && { if [ -n "$gate" ]; then wants+=(token-want-gate); else after+=" token-want-gate"; fi; }
  # a short build's first waits while a critical one waits for its own (501 T37, `pool.rs`' `first_free`)
  [ -n "$lent" ] && [ -z "$critical" ] && [ "${#wants[@]}" -eq 2 ] && after=token-want-critical
  kind=$(_build_slot_kind "$dir" "$full" "$reserved0" "$express0" "$critical" "$gate")
  # the token a long build that waits may be lent, at the full count and no hand-set one (`pool.rs`' `borrowed`)
  if [ -n "$lent" ] && [ -z "$critical" ] && [ "${KARO_TOOL_BUILD_SLOT:-}" != small ] && [ -z "${KARO_BUILD_TOKENS:-}" ] \
    && [ "$count" -eq "$full" ] && [ "$reserved" -gt 1 ] && _build_slot_lend_idle "$dir"; then spare=$((reserved - 1)); fi
  return 0
}

# ONE BUILD OF A TARGET DIRECTORY HOLDS TOKENS (519 T13): cargo holds `<target>/<profile>/.cargo-lock` for the length of a build, so a second
# cargo of that directory waits on it. Given a token first, it held that token all the while: on 2026-12-23 one tree's second tool
# build held one for 1301 s with no CPU used, and another tree's check waited 1685 s for a token. So a launcher names its build directory
# in BUILD_SLOT_TARGET, and a build waits for that directory before it stands in the token's line, at every look: its ticket and marks go
# with it, or others would give way to a build that cannot start, and it comes back at its first start time, in its old place. There is
# no ceiling: past one it would hold an idle token again. A build's slot is kept, since places are plenty and tokens are the line.
# THE TURN: cargo takes its lock only a while after it starts, so two builds that saw it free would each hold a token. A build with a
# token takes `.karo-turn` beside the lock, never waiting for it, and holds it until `build_slot_drop`; one that finds it taken gives its
# token back. Only a build with a token takes it, so a short build never waits behind a long one still in line. The checks' builds look
# at both files and take the turn too (`target_lock.rs`).
# _build_slot_busy: true while another build holds BUILD_SLOT_TARGET, by either file; never where none is named or a file cannot be locked
# PROCESS: COMPILER_PLACES_SHARED.no_place_held_idle
_build_slot_busy() {
  local f
  [ -n "${BUILD_SLOT_TARGET:-}" ] || return 1
  for f in .cargo-lock .karo-turn; do
    [ -e "$BUILD_SLOT_TARGET/$f" ] || continue
    # (a shared look, so that two looks at once never read each other as a build)
    flock -n -s -E 75 "$BUILD_SLOT_TARGET/$f" true 2>/dev/null; [ $? -eq 75 ] && return 0
  done
  return 1
}

# _build_slot_turn: with a token just taken (<rc> 0, its caller's), the turn taken too, its descriptor in BUILD_SLOT_TURN; false, the token given back,
# where another build has it. True with no token, no directory named or no file to lock
_build_slot_turn() {
  local fd
  [ "$rc" -eq 0 ] && [ -n "${BUILD_SLOT_TARGET:-}" ] || return 0
  mkdir -p "$BUILD_SLOT_TARGET" 2>/dev/null; { exec {fd}<> "$BUILD_SLOT_TARGET/.karo-turn"; } 2>/dev/null || return 0
  flock -n -E 75 "$fd" 2>/dev/null; [ $? -eq 75 ] || { BUILD_SLOT_TURN=$fd; return 0; }
  exec {fd}>&- {_BUILD_SLOT_TOKEN}>&-
  return 1
}

# _build_slot_line_join, _build_slot_line_leave: the token's line stood in and left, by `_build_slot_join`'s own names - the ticket, from its first
# start on, and a shared lock on each of its waiter's marks
_build_slot_line_join() {
  [ -z "$stood" ] || return 0
  stood=1 line0=${line0:-$kind} line1=$kind
  _build_slot_ticket "$dir" "$kind" "$began"
  for want in "${wants[@]}"; do
    { exec {wfd}<> "$dir/$want"; } 2>/dev/null || continue
    if flock -s "$wfd" 2>/dev/null; then wfds+=("$wfd"); else exec {wfd}>&-; fi
  done
}
_build_slot_line_leave() {
  for wfd in "${wfds[@]}"; do exec {wfd}>&-; done
  wfds=() stood= _BUILD_SLOT_STOOD=
  _build_slot_ticket_drop
}

# _build_slot_laid <dir> <name> <default> [none]: a count of the builds in _BUILD_SLOT_LAID - the setting `make tiers SET=<name>=<n>` lays
# beside the tokens (`compiler-places`, `build-wide`, `critical-places`, `short-places`), read by the rule of `karo_lane::compiler_places` (one
# or two digits, no zero in front; 0 alone only where [none] is given), else <default>. A run's own `KARO_BUILD_*` variable stands over it, and
# the memory limit's scaling applies to it
_build_slot_laid() {
  local word=
  { read -r word < "$1/$2"; } 2>/dev/null
  case $word in [1-9]|[1-9][0-9]) ;; 0) [ -n "${4:-}" ] || word=$3 ;; *) word=$3 ;; esac
  _BUILD_SLOT_LAID=$word
}

# _build_slot_limit <dir>: the live memory limit in MiB in _BUILD_SLOT_LIMIT, empty where there is none (`mem_limit.rs`' `live`)
_build_slot_limit() {
  local own= sampled= at now
  { read -r own < "${KARO_MEM_CGROUP:-/sys/fs/cgroup}/memory.max"; } 2>/dev/null
  if at=$(stat -c %Y "$1/mem-limit" 2>/dev/null); then
    printf -v now '%(%s)T' -1
    # PROCESS: COMPILER_PLACES_SHARED.limit_lowers_places - a GUESS: `mem_limit.rs`' `FRESH_S`
    [ $((now - at)) -le 60 ] && { read -r sampled < "$1/mem-limit"; } 2>/dev/null
  fi
  case $own in *[!0-9]*) own= ;; esac
  case $sampled in *[!0-9]*) sampled= ;; esac
  [ -n "$sampled" ] && { [ -z "$own" ] || [ "$sampled" -lt "$own" ]; } && own=$sampled
  _BUILD_SLOT_LIMIT=${own:+$((own / 1048576))}
}

# _build_slot_wide <count>, _build_slot_tokens <count>: the wide slots and the tokens at _BUILD_SLOT_LIMIT, <count> at the full one
# (`mem_limit.rs`' `wide` and `tokens`, its `HEADROOM_MIB` 3072, `TWO_WIDE_MIB` 6052, `BASE_MIB` 3922 and `RUSTC_MIB` 241)
_build_slot_wide() {
  if [ -n "$_BUILD_SLOT_LIMIT" ] && [ "$1" -gt 1 ] && [ $((_BUILD_SLOT_LIMIT - 3072)) -lt 6052 ]; then echo 1; else echo "$1"; fi
}
_build_slot_tokens() {
  local n=$1
  [ -n "$_BUILD_SLOT_LIMIT" ] && n=$(((_BUILD_SLOT_LIMIT - 3072 - 3922) / 241))
  [ "$n" -lt 1 ] && n=1
  if [ "$n" -lt "$1" ]; then echo "$n"; else echo "$1"; fi
}

# _build_slot_token <dir> <from> <count>: a token free at this instant taken, its descriptor in _BUILD_SLOT_TOKEN - 0; 1 where every
# one from <from> is held; 2 where a token file cannot be opened
_build_slot_token() {
  local i fd
  for ((i = $2; i < $3; i++)); do
    { exec {fd}<> "$1/token-$i"; } 2>/dev/null || return 2
    if flock -n "$fd" 2>/dev/null; then _BUILD_SLOT_TOKEN=$fd _BUILD_SLOT_TOKEN_NAME=token-$i; return 0; fi
    exec {fd}>&-
  done
  return 1
}

# _build_slot_lend_idle <dir>: how long the critical path's last token stands idle before a long build is lent it, in microseconds in
# _BUILD_SLOT_LEND_IDLE; 1 where the word is `off` (`policy.rs`' `lend`)
_build_slot_lend_idle() {
  local word=${KARO_BUILD_LEND_IDLE:-}
  [ -n "${word//[[:space:]]/}" ] || { [ -r "$1/lend-idle" ] && read -r word < "$1/lend-idle"; }
  word=${word//[[:space:]]/}
  [ "$word" = off ] && return 1
  # PROCESS: COMPILER_PLACES_SHARED.idle_critical_place_lent - a GUESS: `slot/policy.rs`'s `LEND_DEFAULT`
  case $word in ''|*[!0-9]*) word=10 ;; esac
  _BUILD_SLOT_LEND_IDLE=$((10#$word * 1000000))
}

# _build_slot_borrowed <dir> <spare> <kind> <gate>: token <spare> taken for a long build's first, by _build_slot_token's names - 0 once each
# look since _BUILD_SLOT_STOOD found it idle for the knob's time, by the conditions of `pool.rs`' `borrowed`
_build_slot_borrowed() {
  local fd now=${EPOCHREALTIME/[.,]/}
  if ! _build_slot_behind "$1" "$3" && ! _build_slot_wanted "$1" token-want-critical && ! _build_slot_wanted "$1" token-want-more \
    && { [ -n "$4" ] || ! _build_slot_wanted "$1" token-want-gate; } && _build_slot_room "$1" && _build_slot_token "$1" 0 "$2"; then
    # one below it free: looked at first and let go, so the names left are the lent one's
    exec {_BUILD_SLOT_TOKEN}>&-
    if _build_slot_token "$1" "$2" "$(($2 + 1))"; then
      [ -n "$_BUILD_SLOT_STOOD" ] || _BUILD_SLOT_STOOD=$now
      [ $((now - _BUILD_SLOT_STOOD)) -ge "$_BUILD_SLOT_LEND_IDLE" ] && return 0
      fd=$_BUILD_SLOT_TOKEN; exec {fd}>&-
      return 1
    fi
  fi
  _BUILD_SLOT_STOOD=
  return 1
}

# _build_slot_room <dir>: true where the memory in use leaves one build more its room (497 T96): `mem_limit.rs`' `quick`, its
# QUICK_ROOM_MIB 2171 and FRESH_S 60
_build_slot_room() {
  local used= at now
  at=$(stat -c %Y "$1/mem-used" 2>/dev/null) || return 1
  printf -v now '%(%s)T' -1
  # PROCESS: COMPILER_PLACES_SHARED.limit_lowers_places - a GUESS: `mem_limit.rs`' `FRESH_S`
  [ $((now - at)) -le 60 ] && { read -r used < "$1/mem-used"; } 2>/dev/null
  _build_slot_limit "$1"
  case $used in ''|*[!0-9]*) return 1 ;; esac
  # PROCESS: COMPILER_PLACES_SHARED.extra_short_place - a GUESS: `mem_limit.rs`' `QUICK_ROOM_MIB`
  [ -n "$_BUILD_SLOT_LIMIT" ] && [ $((used / 1048576 + 2171)) -le "$_BUILD_SLOT_LIMIT" ]
}

# _build_slot_ninth <dir>: the ninth token taken where it is free and there is room, by _build_slot_token's codes
_build_slot_ninth() {
  local fd
  _build_slot_room "$1" || return 1
  { exec {fd}<> "$1/token-quick"; } 2>/dev/null || return 1
  if flock -n "$fd" 2>/dev/null; then _BUILD_SLOT_TOKEN=$fd _BUILD_SLOT_TOKEN_NAME=token-quick; return 0; fi
  exec {fd}>&-
  return 1
}

# _build_slot_first <dir> <own> <from> <count> <after> <ninth> <kind>: a build's first token, by _build_slot_token's codes - a common one, else
# one of the lane's own, <own> to <from>, else with <ninth> the ninth; none while a call is marked waiting on a mark of
# <after>, a list; none at all while an older ticket of <kind> stands (`_build_slot_behind`)
_build_slot_first() {
  local rc=1 a marked=
  _build_slot_behind "$1" "$7" && return 1
  for a in ${5:-}; do _build_slot_wanted "$1" "$a" && marked=1 && break; done
  [ -z "$marked" ] && { _build_slot_token "$1" "$3" "$4"; rc=$?; }
  [ "$rc" -eq 1 ] && [ "$2" -lt "$3" ] && [ -z "$marked" ] && { _build_slot_token "$1" "$2" "$3"; rc=$?; }
  [ "$rc" -eq 1 ] && [ -n "${6:-}" ] && [ -z "$marked" ] && { _build_slot_ninth "$1"; rc=$?; }
  return "$rc"
}

# THE LONGEST WAITER FIRST (511 T81): the shell's builds stand in the line of `slot/ticket.rs`, which says why and how: a file
# `wait-<kind>-<start>-<pid>-<n>` beside the tokens, locked for the wait and touched at each look, the oldest living one served first.
# _build_slot_kind <dir> <count> <reserved> <express> <critical> <gate>: how the tickets of the calls that may start on the same tokens
# begin, the same words as `pool.rs`' `kind` for the same build, its count the full one. A builder's gate build stands in a line of its
# own: long builds give way to it by its mark, so behind an older long one neither would take a token.
_build_slot_kind() {
  local most=$(($2 - 1)) reserved=$3 express=$4 rank=0 from own=1 lent=0 ninth=0
  [ "$reserved" -gt "$most" ] && reserved=$most
  [ "$express" -gt $((most - reserved)) ] && express=$((most - reserved))
  from=$((reserved + express))
  [ -n "$6" ] && rank=gate
  [ "${KARO_TOOL_BUILD_SLOT:-}" = small ] && rank=1
  [ -n "$5" ] && from=0 express=0
  [ "$from" -eq 0 ] && rank=2
  [ -n "${KARO_BUILD_TOKENS:-}" ] && own=0
  _build_slot_lent "$1" && lent=1
  case $_BUILD_SLOT_WORD in eight|places) ;; *) ninth=1 ;; esac
  echo "wait-$rank-$from-$express-$2-$own$lent$ninth-"
}

# _build_slot_ticket <dir> <kind> <start, in microseconds>: this call's ticket, its path in _BUILD_SLOT_TICKET and its lock's descriptor in
# _BUILD_SLOT_TICKET_FD; neither where it cannot be made. Locked before it has its name, as another's look removes an unlocked one.
_build_slot_ticket() {
  local name fd
  printf -v name '%s%020d-%s-0' "$2" "$(($3 * 1000))" "$BASHPID"
  { exec {fd}<> "$1/new-$name"; } 2>/dev/null || return 0
  if flock -n "$fd" 2>/dev/null && mv "$1/new-$name" "$1/$name" 2>/dev/null; then
    _BUILD_SLOT_TICKET=$1/$name _BUILD_SLOT_TICKET_FD=$fd
  else
    rm -f "$1/new-$name"; exec {fd}>&-
  fi
}
_build_slot_ticket_drop() {
  [ -n "$_BUILD_SLOT_TICKET" ] || return 0
  rm -f "$_BUILD_SLOT_TICKET"; exec {_BUILD_SLOT_TICKET_FD}>&-
  _BUILD_SLOT_TICKET=
}

# _build_slot_behind <dir> <kind>: true where a living ticket of <kind> is older than this call's own, or, with none of its own, stands at
# all. A look touches its own ticket, by a byte written to it (a builtin, so no process); a dead waiter's is removed, and one untouched for
# 30 s, its waiter stopped, is passed over and left.
_build_slot_behind() {
  local LC_ALL=C p fd at now  # names compared by their bytes, as `ticket.rs` does
  [ -n "$_BUILD_SLOT_TICKET" ] && printf . >&"$_BUILD_SLOT_TICKET_FD"
  for p in "$1/$2"*; do
    [ -n "$_BUILD_SLOT_TICKET" ] && ! [[ $p < $_BUILD_SLOT_TICKET ]] && return 1
    { exec {fd}< "$p"; } 2>/dev/null || continue
    if flock -s -n "$fd"; then rm -f "$p"; exec {fd}<&-; continue; fi
    exec {fd}<&-
    at=$(stat -c %Y "$p" 2>/dev/null) || continue
    printf -v now '%(%s)T' -1
    # PROCESS: COMPILER_PLACES_SHARED.longest_waiter_first - a GUESS: `slot/ticket.rs`'s `STALE`
    [ $((now - at)) -lt 30 ] && return 0
  done
  return 1
}

# _build_slot_wanted <dir> [<mark>]: true where a call waits for its first token - a waiter's shared lock on <mark>, `token-want` where
# none is named, stands (`pool.rs`' `waited_on`); no file is none
_build_slot_wanted() {
  local f=$1/${2:-token-want}
  [ -e "$f" ] || return 1
  ! flock -n "$f" true 2>/dev/null
}

# _build_slot_grown <dir> <from> <count> [<own> <common> [<gate>]]: a further token for a running build taken, its descriptor in
# _BUILD_SLOT_TOKEN (`pool.rs`' `grown`): one it may start on while no call waits - or, <own> and <common> given, where idle ones are
# lent, a common one, else the lane's, else the critical path's, each while no call that may take it waits for its first; none for an
# ordinary build (<from> past 0) while a critical one is short of one, its `token-want-more` held (497 T91, `pool.rs`' `MORE`), nor,
# but for <gate> (a builder's gate build), while a builder's gate build is short of one, its `token-want-gate-more` held (499 T57); a
# build's never the critical path's, a critical one's neither, but at the policy's word `one` or `all` (511 T14, S1716)
_build_slot_grown() {
  if [ -z "${5:-}" ]; then ! _build_slot_wanted "$1" && _build_slot_token "$1" "$2" "$3"; return; fi
  [ "$2" -gt 0 ] && _build_slot_wanted "$1" token-want-more && return 1
  [ "$2" -gt 0 ] && [ -z "${6:-}" ] && _build_slot_wanted "$1" token-want-gate-more && return 1
  ! _build_slot_wanted "$1" && _build_slot_token "$1" "$5" "$3" && return 0
  ! _build_slot_wanted "$1" token-want-lane && _build_slot_token "$1" "$4" "$5" && return 0
  # PROCESS: COMPILER_PLACES_SHARED.critical_first - the tokens never lent to an ordinary build, `slot/policy.rs`'s `KEPT`
  local kept=2; _build_slot_word "$1"
  case $_BUILD_SLOT_WORD in one) kept=1 ;; all) kept=0 ;; esac
  ! _build_slot_wanted "$1" token-want-critical && _build_slot_token "$1" "$kept" "$4"
}

# _build_slot_regained <dir> <own> <common> <count>: a common token for a build to stand on in its lent one's stead, its descriptor in
# _BUILD_SLOT_TOKEN (`pool.rs`' `regained`): past the builds that wait, only while a critical build holds the place below the lent one and
# none waits for its first
# PROCESS: COMPILER_PLACES_SHARED.idle_critical_place_lent
_build_slot_regained() {
  local fd
  if _build_slot_token "$1" 0 $(($2 - 1)); then fd=$_BUILD_SLOT_TOKEN; exec {fd}>&-; return 1; fi
  ! _build_slot_wanted "$1" token-want-critical && _build_slot_token "$1" "$3" "$4"
}

# _build_slot_broker <dir> <fifo> <from> <count> <launcher pid> [<own> <common> [<gate> [<lent>]]]: THE SHELL'S BROKER (477 T707), `pool.rs`' `broke` - each tick every
# byte in the fifo read back and its token freed (one offered and left unread, or one cargo gave back); a byte offered while no call
# waits for its first token, one token taken for it; an offer a quiet away after a byte came back, or none was free. It ends once
# the drop removes the fifo or the launcher is gone (a launcher killed leaves no broker holding tokens), every token it holds freed.
# IT NEVER BLOCKS (497 T12): bash's timed read looks, then reads, and a byte cargo takes between the two leaves that read waiting past
# its timeout - for good where the cargo is then killed, its launcher waiting on the broker at the drop with its first token held
# (2026-12-19, three of them, about 58 minutes). So the fifo is looked at (`read -t 0` reads nothing) and emptied by a `dd` that cannot
# wait, started only where a byte stands.
# SHORT OF A TOKEN, a critical build's broker holds a shared lock on `token-want-more` until a byte comes back (497 T91): its looks are a
# quiet apart, 250 ms, where `pool.rs`' brokers look every 25 ms, so in a race for a token freed it is seldom the first to look.
# A builder's gate build's broker (<gate>) holds `token-want-gate-more` so (499 T57).
# WHERE THE BUILD'S FIRST IS A LENT ONE (<lent>), the first common token it would offer is kept in its stead and the lent one let go
# (`pool.rs`' `give_back`): the lock is the open file's, the launcher's too.
# The tick sleeps on a fifo of its own (`<fifo>.tick`, which no one writes), so a tick starts no process.
# THE MOST IT LENT (499 T55): each time it holds more tokens than ever before, the count is written to `<fifo>.lent` (a builtin, no
# process), which the drop reads once it has ended and removes.
_build_slot_broker() {
  local dir=$1 fifo=$2 from=$3 count=$4 parent=$5 own=${6:-} common=${7:-} gate=${8:-} loan=${9:-} first= want=token-want-more efd sfd held=() back got bytes fd now next=0 short= peak=0
  # PROCESS: GUESS - `pool.rs`' `TICK` and `QUIET`
  local tick=0.025 quiet=250000
  [ -n "${BUILD_SLOT_FD:-}" ] && exec {BUILD_SLOT_FD}>&-
  [ -n "${BUILD_SLOT_TURN:-}" ] && exec {BUILD_SLOT_TURN}>&-
  if [ -n "$loan" ]; then first=$BUILD_SLOT_TOKEN; elif [ -n "${BUILD_SLOT_TOKEN:-}" ]; then exec {BUILD_SLOT_TOKEN}>&-; fi
  { exec {efd}<> "$fifo" && exec {sfd}<> "$fifo.tick"; } 2>/dev/null || return 0
  while [ -p "$fifo" ] && [ -d "/proc/$parent" ]; do
    read -r -t "$tick" -u "$sfd" _
    bytes=
    read -r -t 0 -u "$efd" _ && bytes=$(dd if="$fifo" iflag=nonblock bs=64 count=1 2>/dev/null)
    back=${#bytes} got=${#bytes}
    while [ "$back" -gt 0 ] && [ "${#held[@]}" -gt 0 ]; do
      fd=${held[-1]}; exec {fd}>&-; unset 'held[-1]'; back=$((back - 1))
    done
    now=${EPOCHREALTIME/[.,]/}
    [ "$got" -gt 0 ] && { next=$((now + quiet)); [ -z "$short" ] || { exec {short}>&-; short=; }; }
    [ "$now" -ge "$next" ] || continue
    if [ -n "$first" ] && _build_slot_regained "$dir" "$own" "$common" "$count"; then flock -u "$first"; exec {first}>&-; first=; continue; fi
    if ! _build_slot_grown "$dir" "$from" "$count" "$own" "$common" "$gate"; then
      next=$((now + quiet))
      [ -n "$gate" ] && want=token-want-gate-more
      if [ -z "$short" ] && { [ "$from" -eq 0 ] || [ -n "$gate" ]; } && [ -n "$common" ] && { exec {short}<> "$dir/$want"; } 2>/dev/null; then
        flock -s "$short" 2>/dev/null || { exec {short}>&-; short=; }
      fi
      continue
    fi
    fd=$_BUILD_SLOT_TOKEN
    # (<fd> stays open to this broker's end, the build's first from here)
    if [ -n "$first" ] && [ "${_BUILD_SLOT_TOKEN_NAME#token-}" -ge "$common" ]; then flock -u "$first"; exec {first}>&-; first=; continue; fi
    if printf + >&"$efd"; then held+=("$fd")
      [ "${#held[@]}" -gt "$peak" ] && { peak=${#held[@]}; printf "%s\n" "$peak" > "$fifo.lent"; }
    else exec {fd}>&-; fi
  done
  return 0
}
