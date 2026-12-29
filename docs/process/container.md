# Container: launching, fresh-container init, dependencies

*Project reference, split out of [`../CLAUDE.md`](../../CLAUDE.md) so it is loaded on demand rather than in every session's context. CLAUDE.md keeps the short always-on version of these rules and points here for the full spec.*

**Load this file when:** launching or rebuilding the dev container, or writing its secrets file, or the coordinating session is told the memory limit changed, or something that used to work now fails with "command not found" / "No module named" / "resvg not found", or you are adding a permanent dependency.

---

<!-- PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.caches_on_host_mount -->
**Launching the container**: prefer `launch-container` over a hand-edited podman command - it is the ONE copy of that script, in the GM's this-laptop repo since 2026-10-03 (`~/this-laptop/host-scripts/launch-container.sh` on the host; before that it lived in gm-assistant). Inside the container it is readable, read-only, at `/host-scripts/launch-container.sh`; to change it, `/host-scripts/propose launch-container.sh` queues a proposal for the GM's host session to review (see `/host-scripts/CLAUDE.md`). Run it from THIS repo root: if this repo's container is already running it opens a fresh `bash` shell inside that one (and prints the ports it has published); otherwise it starts a new detached container named `claude-<repo-dir>` (PID 1 is `sleep infinity` and every terminal - including the first - is a `podman exec` shell, so exiting any terminal leaves the container and the other shells running; it persists until `--fresh` or `podman rm -f`), mounting the repo at `/diagram` plus the host `~/.claude/` and `~/.claude.json`, `/host-scripts` (read-only) and `/proposed-host-script-updates`, and publishing/mounting whatever the repo's `CLAUDE.md` declares. Those declarations are greppable HTML comments at the top of `CLAUDE.md`: `container-workdir` (where the repo mounts - `/diagram`), `container-mounts` (HOST:CONTAINER; here `..:/host-l7r-repo`, the GM's whole `l7r` checkout - the same mount gm-assistant declares - so the setting notes the research cites are at `/host-l7r-repo/gm-assistant/setting/` and the canonical `l7r.md` at `/host-l7r-repo/setting/l7r.md`; and the two build caches, `.cargo-cache` and `.tools-cache`, which a rebuilt container so keeps, both mounted and in use since the remake of 2026-12-28: `docs/process/BUILD_CACHE_OUTLIVES_CONTAINER/`; `~/.local/share/diagram-private` at `/home/agent/.config/l7r`; the laptop's `/mnt/ext` at `/ext`, under which the external drive's `/ext/builds` holds some trees' build folders; and `l7r/karo`, the factory's own project, at `/karo`), and `container-ports` (HOST:CONTAINER - this repository serves nothing and declares none; the script notes that and publishes nothing). Mount host paths are resolved relative to the repo root (or `~`, or absolute) - the GM keeps each project repo as a sibling inside the `l7r` notes repo (`<l7r>/diagram`, `<l7r>/gm-assistant`, `<l7r>/character-sheet`, ...), so `..` is always the canonical `l7r` checkout regardless of where the tree lives. The same script works for the GM's other repos - each just needs its own directive lines. `--fresh` recreates from scratch; `--no-ports` skips publishing; `--no-claude` skips mounting the host `~/.claude*` (use it on a shared/work machine so the container does not inherit that host's default Claude account - log in fresh inside instead; `CLAUDE_SRC=/path` points at a specific config dir).

A fresh launch also does two things on its way to the shell, both skipped when attaching to a container that already exists. It runs **`claude update` inside the container** (`--no-update` skips it): the `claude` binary lives in the container's own `~/.local/bin`, *not* in the mounted `~/.claude`, so it does not persist across rebuilds and every fresh container would otherwise start on whatever build the image shipped - and `podman pull` cannot help, since the image itself is only rebuilt occasionally. And it **seeds `~/.bash_history` with `claude --dangerously-skip-permissions`**, so the first thing you do in the new container is press Up and Enter. Both steps are best-effort: they warn and continue rather than costing you the shell.

**`.claude.json is corrupted: JSON Parse error` from a `claude` start** (S2881): the container was made before 2026-12-29 and mounts that file by
itself, so Claude Code cannot replace it by a rename and writes it in place, where another start can read it half written. `grep claude.json
/proc/self/mountinfo` prints a line in such a container and nothing in a mended one. The mend is a container made anew, a stop and start not
being enough (`/host-scripts/CLAUDE.md`, "One settings file"). Until then start it again some 15 seconds later; a builder of the lane's runner
that ends so is briefed again by the runner.

**Fresh-container init (start here on every new container)**: the container is launched via `launch-container` (see above) - it bind-mounts the repo at `/diagram`, the `l7r` checkout at `/host-l7r-repo` (so gm-assistant is `/host-l7r-repo/gm-assistant`), and the host's `~/.claude/` into `/home/agent/`, with `~/.claude.json` a link into it, so Claude Code auth, preferences, agents, skills and session transcripts (under `~/.claude/projects/-diagram/`) all persist across container rebuilds. Auto-memory is OFF for this project (`autoMemoryEnabled: false` in `.claude/settings.json`; the GM, 2026-10-26): a lesson becomes a guard, a doc or a task, never a memory nothing checks. `/host-l7r-repo/setting/l7r.md` is the canonical the setting notes derive from; this repository reads the derived notes in `/host-l7r-repo/gm-assistant/setting/` and never edits the canonical. **It runs itself** (2026-10-04): the SessionStart hook in `.claude/settings.json` runs `setup-dev-env.sh --ensure` when any session starts. On a fresh container (or after a re-lock) it installs everything under a lock and says so in one line, with its log at `~/.cache/l7r-dev-env.log`; after that it is a 30 ms no-op, keyed by a stamp in `~/.cache` that a rebuild wipes along with the pip and apt state. It was added when a fresh container ran the reference map red with "No module named 'shapely'" because nothing had run the script. By hand, from the repo root:

```
scripts/container/setup-dev-env.sh          # install everything missing, then verify
scripts/container/setup-dev-env.sh --check  # verify only (~3s, no network) - is this container healthy?
scripts/container/setup-dev-env.sh --ensure # install once per container, then a no-op (what the SessionStart hook runs)
```

That installs the apt packages (`resvg` + the DejaVu faces the diagram renderer needs) then proves each one works rather than assuming it. (It also installs the headless Chromium the browser crate drives, pinned by `scripts/container/chromium.pin`, through `scripts/container/install-chromium.sh` - feature 449 T146, where Playwright's own download for the interactive-map test, feature 134, was retired. The webapp and its screenshot suite stayed in gm-assistant at the split, feature 131, and this repository's first fresh container found the script still installing from `webapp/requirements.txt`, a file that does not exist here.) Run it on every fresh container, and run `--check` the moment something that used to work fails with "command not found" / "No module named" / "resvg not found" - a container rebuild keeps only what is mounted (the repo, `~/.claude`, and the build caches as said above), so a rebuilt container looks subtly broken until this has run. (Real cost of not having it, 2026-07-25, in gm-assistant: a rebuilt container had silently lost `resvg`, and the failure surfaced as three mystery test failures a full gate run into a feature.)

The renderer's two system packages, if you need them by hand: `which resvg >/dev/null || sudo apt-get install -y resvg`
and `[ -f /usr/share/fonts/truetype/dejavu/DejaVuSerif-Italic.ttf ] || sudo apt-get install -y fonts-dejavu-extra`.
resvg is required, with deliberately no rsvg-convert fallback (profiled on Tango, 2026-07: rsvg-convert took ~16 s at
2600 px, most of it on geometry outside the cropped viewBox; resvg culls it and renders the same SVG in ~0.6 s). Both
installs matter: resvg's generic-family defaults name MS fonts, so `serif` maps to DejaVu Serif via `--serif-family`, and
resvg does not synthesize oblique, so without the real italic faces every italic label silently renders upright.

After that, from your worktree's root (`/diagram/.worktrees/coordinator`, or the pool tree a brief names; [`worktrees.md`](worktrees.md), "The layout"), `make quick` and then `make done` should pass (the Rust crates' static checks and tests, the guard suites; pytest left with the Python tests, feature 449 T213). In a FRESH tree run `make map` first: the pool's live renders are gitignored, so a fresh checkout has none, and `make map` regenerates the reference hamlet with its render (~30 s).

<!-- PROCESS: SECRET_NEVER_COMMITTED.kept_in_ignored_file -->
**The secrets file, by hand**: a push to GitHub needs a token, which the tools read from `development-secrets.ini`. Write it at the
main checkout's root, `/diagram/development-secrets.ini`, where every tree under `/diagram/.worktrees/` finds it. Git ignores the file,
so a fresh checkout has none; never commit it. Its whole contents, the token put after the `=`:

```
[github]
codebuild_pat =
```

The value is a GitHub fine-grained personal access token that may push to `EliAndrewC/diagram`. The first of these that can be read is
used, alone: the file the `DIAGRAM_SECRETS` environment variable names, the working tree's own, the main checkout's, then
`/host-l7r-repo/gm-assistant/webapp/development-secrets.ini` (`rust/gate/crates/ci/src/ci/config.rs`).

<!-- PROCESS: CONTAINER_MISSING_PROGRAM_SUDO.sudo_reminder -->
**INSTALL WHAT YOU NEED - never work around a missing dependency.** This container has **passwordless sudo** precisely so a session can `sudo apt-get install` anything it wants without asking, and pip installs are equally free. Adding a dependency is a normal, cheap decision here, not a last resort: if a library would make an approach simpler, faster, or more correct, install it and use it. Never reject a design *because* the dependency is not currently installed - that reasoning is invalid in this repo. (A package wanted for good is told to the session, a builder's in its report's FOR THE SESSION: the container's list of packages is Host's. Its check, and its install where a container lacks it, go in `setup-dev-env.sh`. A one-off exploratory install needs none of that.)

<!-- PROCESS: CONTAINER_MISSING_PROGRAM_SUDO.names_kept -->
**AN INSTALL LEAVES THE COMMAND NAMES WHERE THEY POINTED** (S1531). The container is every tree's, and a package can take a name they all use: `gawk` became `awk` on 2026-12-25 and turned `develop`'s own check red (r720). So `dpkg` runs `scripts/container/keep-commands.sh` before and after each of its runs, installed by `setup-dev-env.sh`: a name `update-alternatives` holds that the install moved is put back, and the install's output says so. Call the new program by its own name (`gawk`, not `awk`). To move a name on purpose, run `sudo update-alternatives --set` after the install.

`scripts/container/` holds the container's own setup: `setup-dev-env.sh`, the installers it calls and the versions they pin. The system-prompt text its `claude()` wrapper loads is `docs/instructions/append-system-prompt.md`. `setup-dev-env.sh` may freely `apt-get install`; it refuses to run outside a container so it cannot spray packages across the GM's laptop. (It was a separate top-level directory until 2026-10-08; everything in `scripts/` runs inside the container, the hooks included, so the split marked nothing.)

No Python package is installed: the last Python went with feature 449 T158, and with it ruff, `pyproject.toml` and the two pip lockfiles (`requirements.txt`, `requirements-dev.txt`, readable in git history). The tools are Rust, built by cargo from `rust/Cargo.lock`.

**What is deliberately NOT here** (feature 131): the webapp, its Playwright screenshot suite, its Fly deployment and its port/server-binding rules all stayed in gm-assistant with the webapp - see that repository's `docs/process/container.md`. The one cross-repo fact that still matters here is the `l7r` namespace: `l7r/` is a PEP 420 namespace portion that shares its parent with the webapp's `l7r.app` when both are on one `sys.path`, which is why it must never gain an `__init__.py` (`tests/test_namespace_portion.py` guards it).

**Effort and headless sessions** (feature 293, `F293/report.md`; the GM kept `medium` as the default).
Precedence: `CLAUDE_CODE_EFFORT_LEVEL` > `--effort` > settings, and the environment variable also overrides an agent
file's `effort`; an agent file's `effort` beats the session's, and an ad-hoc agent inherits the session's. Every
transcript record carries an `effort` field - measure it rather than assume. A headless `claude -p` session is never
woken for background work (a backgrounded Bash, a detached make, a background agent), so tell one to run long work in
the foreground. `make` exports its command-line variables to children through `MAKEFLAGS`: strip them before launching
a session from a make target.

**Host diagnostics**: `/host-scripts/claude-diagnostics/client/host-diag '<cmd>'` runs a read-only command on the host as
the unprivileged `claude-diag` account - `journalctl` (`-k` for the kernel), most of `/var/log`, cgroup files, and the
allowlisted `sudo -u eli /usr/local/libexec/claude-diag/podman-diag ...`, `.../user-systemctl ...`, `.../varlog-read ...`
and `oomctl dump`. The GM set it up (2026-09-28, after systemd-oomd killed the whole container five times; the same
grant script turned oomd's memory-pressure kill off for user@.service, verified by both monitored lists being empty in
`oomctl dump`) and welcomes diagnostics without asking; the host user's home stays unreadable and nothing runs as root.
A change is a change to the grant script, which the GM reviews and runs. A container without `/host-scripts` predates
the mount and needs `launch-container --fresh`.

## The memory limit lowered while work runs

<!-- PROCESS: COMPILER_PLACES_SHARED.limit_lowers_places -->
From time to time the GM lowers the memory the containers may use, from 10 GiB to 8 for a meeting or a screen share, and raises it
again after (`F489/request/04-2026-12-18-the-status-line-s-builders.md`, "2026-12-18: the container's memory limit lowered from time
to time; the queued count's waits"). The host's meeting mode lowers the cap of the slice all the containers share, which no file in
the container shows; the memory sampler reads it through `host-diag`, beside the container's own `memory.max`, and the lower of the
two counts.

**What the coordinating session does.** `make lane-wait` ends with a line opening `lane: the memory limit changed`, with the old limit,
the new one and what was stepped. Tell the GM what it says. Nothing else: stop no builder, set no count by hand, hold nothing. The same
line comes when the limit is raised. The change the host makes each day, 10 to 12 GiB at 1 AM ET and back at 6, is no news: its line is recorded
and wakes nobody.

**What steps by itself** (489 T76, `rust/gate/crates/memory/src/mem_limit.rs`):

| | at 10 GiB | at 8 GiB |
|---|---|---|
| builders | the recorded count, back in one step once the limit has been whole for 10 minutes (the knob `step-up-builders`) | one fewer at once; a further one each 10 minutes while memory in use is over 5 GiB; never under two |
| wide build slots | 2 and the 14 room slots (2 at the build policy `places`) | 1 |
| compiler tokens | 8 | 4 |

A builder at work keeps its tree and a build under way its place, so memory falls as they end. If no sampler runs (`make sampler`),
only a change to the container's own `memory.max` is seen: `make sampler-start`. Under about 7 GiB the figures leave one slot and one
token, and the kernel may still end a compile at the cap: say so to the GM.
