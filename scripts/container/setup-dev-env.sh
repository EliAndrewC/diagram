#!/bin/bash
# Install every dependency this repo needs, INSIDE the dev container. Idempotent - safe to re-run.
#
#   scripts/container/setup-dev-env.sh          install anything missing, then verify
#   scripts/container/setup-dev-env.sh --check  verify only (fast, no network), exit 1 if anything is missing
#   scripts/container/setup-dev-env.sh --ensure install once per container, then a no-op (the SessionStart hook)
#   scripts/container/setup-dev-env.sh --git-config  the main checkout's git config alone (no install; the test seam, 475 T02)
#   scripts/container/setup-dev-env.sh --private-programs  the links to the programs kept beside the keys alone (no install; a test seam)
#
# Run this on a fresh container, and any time something that used to work stops working with a
# "command not found" / "No module named" / "resvg not found" error. A container rebuild does NOT
# preserve apt or pip state (only the bind-mounted repo and ~/.claude survive), so a rebuilt
# container looks subtly broken until this has run: the symptom on 2026-07-25 was three diagram
# tests failing because `resvg` had vanished, which cost a full gate run to diagnose.
#
# It assumes it is running inside the container and may freely apt-get install (it refuses to run
# outside one). It lived in a separate top-level directory until 2026-10-08, when the GM folded that
# directory into scripts/container/: every script here runs inside the container, the hooks included.
set -euo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
# PROCESS: HOOK_AND_GUARD_BRANCH.shell_from_develop
# the copy kept with develop's tools build, which the SessionStart hook runs, is no checkout: SERVES is the main checkout it serves, and
# CRATES the tree whose locked crates are fetched, the one the build came from
SERVES= CRATES=$REPO
if [ -r "$REPO/main-checkout" ]; then
    read -r SERVES < "$REPO/main-checkout"
    read -r CRATES < "$REPO/clone" || CRATES=$SERVES
    [ -d "$CRATES/rust" ] || CRATES=$SERVES
fi
CHECK_ONLY=0
[ "${1:-}" = "--check" ] && CHECK_ONLY=1
ENSURE=0
[ "${1:-}" = "--ensure" ] && ENSURE=1
SUDO=sudo; [ "$(id -u)" = 0 ] && SUDO=""

in_container() { [ -f /run/.containerenv ] || [ -f /.dockerenv ]; }

# ---- main's repo-local git config ---------------------------------------------------------------
# A function so `--git-config` runs this section alone (feature 475 T02, from 463 T83): no apt, no sudo, no download and no
# ~/.bashrc, and no container check, since it installs nothing - the seam tests/hooks/test-setup-dev-env.sh drives, in a scratch
# HOME and repository, in both shapes of the main checkout below. The full run calls it where the section always ran.
main_git_config() {
    # A fresh checkout has neither setting and the procedure's first push is refused for both (measured
    # 2026-08-25, the split repository's first session). SET HERE AND NOWHERE ELSE (494 T93): by the container's setup, and by
    # `make builder-tree` where it makes a tree (`--git-config`); no run of scripts/sync-with-main.sh asks for them.
    echo "==> main's repo-local git config"
    # THE MAIN CHECKOUT FROM THE LAYOUT RESOLVER (feature 463 T069, plan D2): `l7r-gate.sh layout main-checkout`, asked in this tree
    # unbuilt - develop's shared tools build where on (L7R_GATE_TOOLS), else this tree's binary (a fresh container has none yet,
    # and this runs before any build); no answer - no binary - leaves this script's own tree. That arm is no old shape's and stays
    # (476 T54, step 11): the SessionStart hook runs this from /diagram, the main checkout itself, and from a linked tree under
    # /diagram/.worktrees/ a repo-local setting is written to the common directory's config, the main checkout's own.
    MAIN=$SERVES
    [ -n "$MAIN" ] || MAIN=$(cd "$REPO" && L7R_GATE_TOOLS=1 L7R_GATE_STALE_OK=1 L7R_GATE_NO_BUILD=1 "$REPO/scripts/gates/l7r-gate.sh" layout main-checkout 2>/dev/null) || MAIN=$REPO
    [ -n "$MAIN" ] || MAIN=$REPO
    if [ "$(git -C "$MAIN" config --get receive.denyCurrentBranch || true)" != updateInstead ]; then
        git -C "$MAIN" config receive.denyCurrentBranch updateInstead && echo "    set receive.denyCurrentBranch=updateInstead"
    fi
    # THE COMMITTER IDENTITY IS THE GM'S SHARED ONE (GM 2026-08-27, feature 133 T51): ~/.claude is the
    # one home directory mounted into every working container, so ~/.claude/gitconfig holds the name
    # and address once, and each container's ~/.gitconfig includes it. Deriving from main's tip author
    # (the previous rule) was a loop - the last commit's address became the next one's forever.
    if [ -f "$HOME/.claude/gitconfig" ]; then
        if ! grep -qs 'claude/gitconfig' "$HOME/.gitconfig" 2>/dev/null; then
            printf '[include]\n\tpath = ~/.claude/gitconfig\n' >> "$HOME/.gitconfig" && echo "    ~/.gitconfig includes ~/.claude/gitconfig"
        fi
        git -C "$MAIN" config user.name "$(git config --file "$HOME/.claude/gitconfig" --get user.name)"
        git -C "$MAIN" config user.email "$(git config --file "$HOME/.claude/gitconfig" --get user.email)"
        echo "    committer identity from ~/.claude/gitconfig: $(git -C "$MAIN" config user.name) <$(git -C "$MAIN" config user.email)>"
    elif [ -z "$(git -C "$MAIN" config --get user.email || true)" ] && [ -n "$(git -C "$MAIN" log -1 --format=%ae 2>/dev/null)" ]; then
        git -C "$MAIN" config user.name "$(git -C "$MAIN" log -1 --format=%an)"
        git -C "$MAIN" config user.email "$(git -C "$MAIN" log -1 --format=%ae)"
        echo "    set committer identity from main's tip author (no ~/.claude/gitconfig): $(git -C "$MAIN" config user.name) <$(git -C "$MAIN" config user.email)>"
    fi

    # A FILE'S NAME PRINTED AS IT IS (S2283): git otherwise quotes one that is not ASCII, as 40 glossary entries' are, and a script that
    # takes the quoted text as a path finds no such file. The Rust tools set the same where they start git (`l7r_os::spawn::unquoted`);
    # this reaches the shell scripts, which start their own.
    if [ "$(git -C "$MAIN" config --get core.quotePath || true)" != false ]; then
        git -C "$MAIN" config core.quotePath false && echo "    set core.quotePath=false (a name that is not ASCII is not quoted)"
    fi

    # PROCESS: RUST_FORMATTED_ON_COMMIT.set_in_every_tree
    # THE PRE-COMMIT FORMAT (477 T665): the hooks are the tree's own scripts/git-hooks/, a path git
    # reads against each worktree's top, so in the common config it reaches every tree, each running its own checkout's hook;
    # `make builder-tree` sets it too, for a pool whose container never ran this.
    if [ "$(git -C "$MAIN" config --get core.hooksPath || true)" != scripts/git-hooks ]; then
        git -C "$MAIN" config core.hooksPath scripts/git-hooks && echo "    set core.hooksPath=scripts/git-hooks (each tree's own pre-commit format)"
    fi

    # A PLAN'S MERGE DRIVER (501 T43): two unfilled stubs added at one end are alike but for their ids, so git's own merge marks a conflict
    # around their headings alone, and a hand keeping both sides leaves one body for two tasks. Set here and not on the pulls alone, since
    # it was a `git merge` run by hand that lost one. What the section rule does not settle, and a binary older than the verb, falls to
    # git's merge by the diff it takes itself (histogram), a conflict as before.
    # PROCESS: PLAN_MERGED_BY_SECTION.set_for_every_tree
    local driver='L7R_GATE_STALE_OK=1 scripts/gates/l7r-gate.sh land --merge-plan %O %A %B %P || git merge-file --diff-algorithm histogram %A %O %B' url
    if [ "$(git -C "$MAIN" config --get merge.plan.driver || true)" != "$driver" ]; then
        git -C "$MAIN" config merge.plan.name "a feature's plan.md, by section (501 T43)"
        git -C "$MAIN" config merge.plan.driver "$driver" && echo "    set the plan.md merge driver"
    fi

    # THE KEYED FILES' MERGE DRIVER (493 T24): the files `.gitattributes` names `keyed` are records under keys that a tool writes, and git's
    # text merge stops where two sides add neighboring ones. Where the rule stops (exit 1) the path stays unmerged: a text merge could join
    # two sides' changes of one record into one neither wrote. No binary, or one older than the verb, falls to git's own merge.
    # PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key
    driver='L7R_GATE_STALE_OK=1 scripts/gates/l7r-gate.sh land --merge-keyed %O %A %B %P; rc=$?; [ $rc -lt 2 ] && exit $rc; git merge-file --diff-algorithm histogram %A %O %B'
    if [ "$(git -C "$MAIN" config --get merge.keyed.driver || true)" != "$driver" ]; then
        git -C "$MAIN" config merge.keyed.name "a tool's records under keys, by key (493 T24)"
        git -C "$MAIN" config merge.keyed.driver "$driver" && echo "    set the keyed files' merge driver"
    fi

    # GIT'S OWN CLEANUP IS THE NIGHT'S (S1418): a lane runner starts one a night (git_cleanup.rs), and git's own start behind a commit stands
    # at this many loose objects, for a time when no runner does. GUESS: some days' worth, the busiest hour seen having made 4,500.
    # PROCESS: DISK_SWEPT_BY_AGE.git_cleaned_nightly
    if [ "$(git -C "$MAIN" config --get gc.auto || true)" != 200000 ]; then
        git -C "$MAIN" config gc.auto 200000 && echo "    set gc.auto=200000 (git's own cleanup is started by night)"
    fi

    # ORIGIN IS THE GM'S: said where it is not GitHub's HTTPS address, never re-pointed (2026-10-03, 463 T071)
    url=$(git -C "$MAIN" config --get remote.origin.url || true)
    if [ "$url" != https://github.com/EliAndrewC/diagram ]; then
        echo "    NOTE - origin of $MAIN is '${url:-none}', not https://github.com/EliAndrewC/diagram; left as it is"
    fi

    # A FILE ADDED UNDER A RENAMED DIRECTORY FOLLOWS THE RENAME (feature 329, research.md R5). Feature 329 moved the
    # project out of the old skill directory; a clone holding a commit that added a file there merges main with
    # `CONFLICT (file location)` under git's default, and the clone that syncs in runs its OWN, pre-move sync script -
    # so the setting lives where every git in the container reads it, not only in the new script.
    if [ "$(git config --global --get merge.directoryRenames || true)" != true ]; then
        git config --global merge.directoryRenames true && echo "    set merge.directoryRenames=true (global)"
    fi
}
if [ "${1:-}" = "--git-config" ]; then
    main_git_config
    exit 0
fi

# THE BUILDER ACCOUNTS' TWO PROGRAMS stand beside the keys in ~/.config/l7r, a private folder of the laptop's where it is mounted, so that
# neither is lost with a container (2026-12-27: both had stood inside the container alone). Linked by name into ~/.local/bin. Without the
# folder nothing is done or said, and a real file of the name is left as it is: it may be the only copy.
private_programs() {
    local name from to
    for name in l7r-claude-account l7r-key-spend; do
        from=$HOME/.config/l7r/bin/$name to=$HOME/.local/bin/$name
        [ -f "$from" ] || continue
        [ -e "$to" ] && [ ! -L "$to" ] && continue
        mkdir -p "$HOME/.local/bin" && ln -sfn "$from" "$to"
    done
}
# its test seam, as --git-config is the section's above
if [ "${1:-}" = "--private-programs" ]; then
    private_programs
    exit 0
fi

# ---- --ensure: provision once per container, a no-op every time after --------------------------
# PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.caches_on_host_mount
# WHY (2026-10-04): a fresh container ran `make _reference` red with "No module named 'shapely'"
# because nothing ran this script - it waited on a session to remember. The SessionStart hook in
# .claude/settings.json now runs `--ensure` on every session start. The STAMP lives in ~/.cache,
# which a container rebuild wipes along with the pip and apt state it vouches for (of ~/.cache only the
# build caches CLAUDE.md's container-mounts line names are kept, each where its host folder exists), and it
# holds a hash of this script and the lockfiles, so a re-lock or
# a new check here provisions again. The fast path is two file reads and a sha256 - milliseconds.
# A flock serializes the sessions that start together in a fresh container. Never fails the hook:
# a failed install prints its log's tail and the command to re-run, then exits 0.
STAMP_DIR="${SETUP_STAMP_DIR:-$HOME/.cache}"
STAMP="$STAMP_DIR/l7r-dev-env.stamp"
# EVERY KEY THIS CONTAINER WAS PROVISIONED FOR, one a line. The stamp holds one, and sessions of two ages run two copies of this script
# (develop's, and the main checkout's where a session's launcher is older): each would find the other's key and install again at every
# session start. So a key listed here is provisioned, and the stamp's own key, which the older copy reads, is left as it stands
KEYS="$STAMP_DIR/l7r-dev-env.keys"
provisioned() { [ "$(cat "$STAMP" 2>/dev/null)" = "$KEY" ] || { [ -e "$STAMP" ] && grep -qxF "$KEY" "$KEYS" 2>/dev/null; }; }
SKILL_DIR="$REPO"
env_key() {
    # the Chromium pin and its installer too (feature 449 T146), and the ONNX Runtime's (T138): a new pinned version provisions every
    # container again
    cat "${BASH_SOURCE[0]}" "$SKILL_DIR/scripts/container/chromium.pin" \
        "$SKILL_DIR/scripts/container/install-chromium.sh" "$SKILL_DIR/scripts/container/onnxruntime.pin" \
        "$SKILL_DIR/scripts/container/install-onnxruntime.sh" "$SKILL_DIR/scripts/container/sccache.pin" \
        "$SKILL_DIR/scripts/container/install-sccache.sh" "$SKILL_DIR/scripts/container/keep-commands.sh" 2>/dev/null | sha256sum | cut -d' ' -f1
}
if [ "$ENSURE" = 1 ]; then
    in_container || exit 0
    KEY=$(env_key)
    provisioned && exit 0
    if [ -n "${SETUP_ENSURE_DRY:-}" ]; then
        echo "setup-dev-env: would provision this container (stamp missing or stale)"
        exit 0
    fi
    mkdir -p "$STAMP_DIR"
    exec 9>"$STAMP_DIR/l7r-dev-env.lock"
    flock 9
    provisioned && exit 0  # another session provisioned it while this one waited
    LOG="$STAMP_DIR/l7r-dev-env.log"
    if bash "${BASH_SOURCE[0]}" >"$LOG" 2>&1; then
        printf '%s\n' "$KEY" >>"$KEYS"
        if [ -s "$STAMP" ]; then touch "$STAMP"; else printf '%s\n' "$KEY" >"$STAMP"; fi
        echo "setup-dev-env: this container was provisioned (fresh container, or the lockfiles moved); log: $LOG"
    else
        echo "setup-dev-env: PROVISIONING FAILED - the dev environment is incomplete. Last lines of $LOG:"
        tail -8 "$LOG"
        echo "Fix it with: bash $REPO/scripts/container/setup-dev-env.sh   (passwordless sudo is available)"
    fi
    exit 0
fi

if ! in_container && [ "${SETUP_ALLOW_HOST:-}" != 1 ]; then
    echo "ERROR: this installs system packages and is meant to run INSIDE the dev container."
    echo "Start one with launch-container (~/this-laptop/host-scripts/launch-container.sh, run from this repository's root), then run this from the repository root."
    echo "(Override on a machine you are sure about: SETUP_ALLOW_HOST=1)"
    exit 1
fi

# ---- what "installed" means, as testable facts ------------------------------------------------
# Each is (label, test command). The SAME list drives --check and the post-install verification, so
# the script can never report success for something it did not actually establish.
ITALIC_FONT=/usr/share/fonts/truetype/dejavu/DejaVuSerif-Italic.ttf
KEEP_COMMANDS=/usr/local/sbin/l7r-keep-commands
KEEP_COMMANDS_CFG=/etc/dpkg/dpkg.cfg.d/l7r-keep-commands
check_all() {
    local bad=0
    _t() { # label, test
        if eval "$2" >/dev/null 2>&1; then
            [ "$CHECK_ONLY" = 1 ] && echo "  ok      $1"
        else
            echo "  MISSING $1"
            bad=1
        fi
    }
    # the diagram renderer. resvg is required (no rsvg-convert fallback - see diagram/SKILL.md for
    # the profile), and the DejaVu ITALIC face matters because resvg does not synthesize oblique:
    # without it every italic map label silently renders upright.
    _t "resvg (diagram PNG renderer)"            "command -v resvg"
    # pdftotext (poppler): the source archive reads a PDF's text with it (the gate's `archive` crate, feature 449 T146); six tooling tests
    # failed on a fresh container without it (feature 328, 2026-10-07).
    _t "pdftotext (poppler, the source archive)" "command -v pdftotext"
    # catdoc: the source archive reads a Word .doc's text with it (454 T11)
    _t "catdoc (a .doc's text, the source archive)" "command -v catdoc"
    _t "jq (the scripts' JSON)"                  "command -v jq"
    # GNU time: `measure crate-split` runs each rustc under it, and its test failed on a rebuilt container without it (r742, 2026-12-27).
    # Asked by its path, since bash's own keyword `time` answers `command -v time` with no program there
    _t "GNU time (measure crate-split)"          "[ -x /usr/bin/time ]"
    _t "DejaVu Serif italic face"                "[ -f $ITALIC_FONT ]"
    # the browser crate's Chromium (feature 449 T146), at the version scripts/container/chromium.pin names
    _t "headless Chromium (the browser crate)"   ". $REPO/scripts/container/chromium.pin && \"\${L7R_CHROMIUM_HOME:-\$HOME/.cache/l7r-chromium}/\$CHROMIUM_VERSION/chrome-headless-shell-linux64/chrome-headless-shell\" --version"
    # the embedder crate's ONNX Runtime (feature 449 T138), at the version scripts/container/onnxruntime.pin names
    _t "ONNX Runtime (the embedder crate)"       ". $REPO/scripts/container/onnxruntime.pin && V=\$ONNXRUNTIME_VERSION && [ -f \"\${L7R_ONNXRUNTIME_HOME:-\$HOME/.cache/l7r-onnxruntime}/\$V/onnxruntime-linux-x64-\$V/lib/libonnxruntime.so.\$V\" ]"
    # the compiler cache a task's first build shares with the other trees (S1527), at the version scripts/container/sccache.pin names
    _t "sccache (a task's first build)"          ". $REPO/scripts/container/sccache.pin && \"\$HOME/.cache/l7r-sccache/\$SCCACHE_VERSION/sccache\" --version"
    # an install leaves the command names every tree uses where they pointed (S1531)
    _t "command names kept over an install"      "cmp -s $REPO/scripts/container/keep-commands.sh $KEEP_COMMANDS && grep -qF 'post-invoke=$KEEP_COMMANDS after' $KEEP_COMMANDS_CFG"
    # no Python package is checked or installed: the last Python and its lint (ruff), lockfiles and pyproject.toml went with
    # feature 449 T158
    # the claude() wrapper that appends this repo's standing authorizations to the system prompt.
    # ~/.bashrc is NOT on a bind mount (only the repo and ~/.claude survive a rebuild), so this has
    # to be re-established on every fresh container exactly like the apt and pip state.
    _t "claude() system-prompt wrapper"          "grep -qF '>>> diagram append-system-prompt >>>' $HOME/.bashrc"
    return $bad
}

if [ "$CHECK_ONLY" = 1 ]; then
    echo "checking dev environment..."
    if check_all; then
        echo "dev environment OK"
        exit 0
    fi
    echo
    echo "run scripts/container/setup-dev-env.sh (no arguments) to install the missing pieces"
    exit 1
fi

# ---- install ----------------------------------------------------------------------------------
# Passwordless sudo is available in this container precisely so a session can install what it needs
# without asking. Never work around a missing dependency - install it.
private_programs
echo "==> system packages (apt)"
if ! command -v resvg >/dev/null 2>&1 || ! command -v pdftotext >/dev/null 2>&1 \
    || ! command -v catdoc >/dev/null 2>&1 || ! command -v jq >/dev/null 2>&1 || [ ! -x /usr/bin/time ] || [ ! -f "$ITALIC_FONT" ]; then
    $SUDO apt-get update -qq
    $SUDO apt-get install -y -qq resvg fonts-dejavu-core fonts-dejavu-extra poppler-utils catdoc jq time
else
    echo "    already present"
fi
# PROCESS: CONTAINER_MISSING_PROGRAM_SUDO.names_kept
# after the container's own packages, whose names are the ones to keep (S1531). A copy, not a link: dpkg runs it as root
$SUDO install -m 755 "$REPO/scripts/container/keep-commands.sh" "$KEEP_COMMANDS"
printf 'pre-invoke=%s before || true\npost-invoke=%s after || true\n' "$KEEP_COMMANDS" "$KEEP_COMMANDS" | $SUDO tee "$KEEP_COMMANDS_CFG" >/dev/null

# The semantic index's model runtime (feature 447; Rust since feature 449 T138, `ask:449-phase4-slices` Q11): the ONNX Runtime the
# embedder crate (`rust/embed/`) loads, Microsoft's release of the version fastembed ran on, pinned by scripts/container/onnxruntime.pin
# and downloaded and checked by install-onnxruntime.sh. It replaced `requirements-semantic.txt`'s fastembed and Python runtime, which
# nothing imports since T138 deleted the Python that did. The model itself (BGE-M3's 8-bit build) stays where fastembed fetched it, the
# mirror's .tooling/model-cache/ on the host disk, so a new container reuses it; the crate never downloads one. Idempotent.
"$REPO/scripts/container/install-onnxruntime.sh"
# the shared compiler cache of a task's first build (S1527). Without it a build is a plain one, so a failed download stops nothing
"$REPO/scripts/container/install-sccache.sh" || echo "    sccache not installed: first builds are plain ones"
# The Rust toolchain for the rebuilt phases (feature 444 FR-010, FR-011: one PyO3 extension module built by maturin, its
# tooling proven on a Rust fixture before the first Rust phase lands). rustup into ~/.cargo, the toolchain pinned (the crate's
# rust-toolchain.toml names the same), clippy and rustfmt for lint and format, llvm-tools for cargo-llvm-cov's coverage floor
# (its release binary, not a compile: a `cargo install` of it builds for minutes); maturin from pip, pinned.
RUST_TOOLCHAIN=1.87.0
if ! command -v rustup >/dev/null 2>&1; then
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y -q --profile minimal --default-toolchain "$RUST_TOOLCHAIN"
fi
# `rustup component add`, not `toolchain install -q`: that one refuses -q (2026-10-30) and left clippy uninstalled
"$HOME/.cargo/bin/rustup" toolchain install "$RUST_TOOLCHAIN" --profile minimal >/dev/null 2>&1
"$HOME/.cargo/bin/rustup" component add --toolchain "$RUST_TOOLCHAIN" clippy rustfmt llvm-tools-preview rust-analyzer >/dev/null 2>&1
# Claude Code's rust-analyzer plugin starts the language server from Claude Code's own PATH, which lacks ~/.cargo/bin when the session
# began before this script put it in ~/.bashrc (2026-11-28: a fresh container's setup failed first, and every session then said
# "rust-analyzer wasn't found"); a link on the system PATH finds it either way.
$SUDO ln -sf "$HOME/.cargo/bin/rust-analyzer" /usr/local/bin/rust-analyzer
# cargo and rustc too: a session's shell without ~/.cargo/bin found neither, and an agent told so installed apt's 1.93.1 beside the
# pinned toolchain (2026-12-22)
$SUDO ln -sf "$HOME/.cargo/bin/cargo" /usr/local/bin/cargo
$SUDO ln -sf "$HOME/.cargo/bin/rustc" /usr/local/bin/rustc
if [ ! -x "$HOME/.cargo/bin/cargo-llvm-cov" ]; then
    curl -sSfL https://github.com/taiki-e/cargo-llvm-cov/releases/download/v0.6.16/cargo-llvm-cov-x86_64-unknown-linux-gnu.tar.gz \
        | tar xz -C "$HOME/.cargo/bin"
fi
# maturin is no longer installed: the PyO3 doors it built went with the Python hamlet engine (feature 444 T39)
# Every locked crate into ~/.cargo/registry: the suites that run cargo offline (the embedder's, `tests/hooks/test-l7r-gate.3.sh`,
# a proxy of 127.0.0.1:9) need them present, and a fresh container had none (2026-11-28: its first land-tooling went red on
# "failed to download from static.crates.io"). Idempotent; a warm registry fetches nothing.
(cd "$CRATES/rust" && "$HOME/.cargo/bin/cargo" fetch --locked -q)
# The headless Chromium the browser crate drives (`rust/browser/`: the source archive's fetch and the glyph crop, feature 449 T146;
# and, since S7, `make page-lit`'s `l7r-browser lit`, T150): Chrome for Testing's headless shell, pinned by
# scripts/container/chromium.pin, downloaded and checked by install-chromium.sh with its libraries and fonts. Playwright's own install
# (`python3 -m playwright install --with-deps chromium`) is retired with it (`ask:449-phase4-slices` Q4: one browser crate, never a
# Playwright dependency). Idempotent.
"$REPO/scripts/container/install-chromium.sh"

# ---- the claude() wrapper ----------------------------------------------------------------------
# WHY a system-prompt append and not a CLAUDE.md line: CLAUDE.md sits BELOW the system prompt in the
# instruction hierarchy, so Claude Code's default "do not call the Agent tool unless the user
# requested it" outranks this project's own mandate to run a review subagent before declaring work
# done. On 2026-07-27 that silently suppressed the required settlement-review pass on three city
# maps - nothing broke and nothing warned, the mandate just lost. --append-system-prompt lands
# after that line with the same authority. The TEXT lives in docs/instructions/append-system-prompt.md
# (version-controlled and reviewable); this only installs the loader.
echo "==> claude() system-prompt wrapper"
# rewrite rather than append-if-absent, so editing the block below actually reaches an existing container
touch "$HOME/.bashrc"
# the marker was 'gm-assistant append-system-prompt' until 2026-10-08 (a leftover of the split); both
# are removed so a container provisioned before the rename does not keep two wrappers
for _m in gm-assistant diagram; do
    if grep -qF ">>> $_m append-system-prompt >>>" "$HOME/.bashrc"; then
        sed -i "/# >>> $_m append-system-prompt >>>/,/# <<< $_m append-system-prompt <<</d" "$HOME/.bashrc"
    fi
done
cat >> "$HOME/.bashrc" <<'BASHRC_BLOCK'
# >>> diagram append-system-prompt >>>
# Appends this repo's standing authorizations to every session's system prompt.
# Edit the text in docs/instructions/append-system-prompt.md - this only loads it.
claude() {
    # THIS repo's copy, wherever the repo is mounted (feature 131): the wrapper is per container,
    # and each repository's container mounts it at its own workdir.
    local _top="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
    local _asp="$_top/docs/instructions/append-system-prompt.md"
    # a checkout of before 2026-12-26 has it here; without this its session would start bare and nothing would say so
    [ -r "$_asp" ] || _asp="$_top/scripts/container/append-system-prompt.md"
    if [ -r "$_asp" ]; then
        command claude --append-system-prompt "$(cat "$_asp")" "$@"
    else
        command claude "$@"
    fi
}
# <<< diagram append-system-prompt <<<
BASHRC_BLOCK
echo "    installed - takes effect in NEW shells (or run: source ~/.bashrc)"

main_git_config

echo "==> verifying"
if check_all; then
    echo
    echo "dev environment ready. Next: make quick"
    echo "(from your tree under /diagram/.worktrees/, never main; \`make map\` first in a fresh tree so"
    echo "the reference hamlet has a render for the pool-artifact tests to check)"
else
    echo
    echo "ERROR: something is still missing after install - see MISSING lines above"
    exit 1
fi
