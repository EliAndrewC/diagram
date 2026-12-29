// PROCESS: RUST_BUILD_SETTINGS.unchanged_from_cache
// ONE COMPILER CACHE FOR ALL TREES (S1527; finished by S1947). Each tree has a target directory of its own, so a task that takes a newer
// base would compile again every library that moved with it. Cargo is given a compiler wrapper (`RUSTC_WRAPPER`, sccache, pinned in
// `scripts/container/sccache.pin`) over one cache, so that a builder compiles only what its own task changed.
//
// WHO FILLS IT: promotion. Its tree's builds go through the cache, and once its tests are green, before `develop` moves, it compiles the
// libraries no test of the batch asked for (`fill.rs`). So `develop`'s tip, which trees are handed out at, stands in the cache whole.
//
// WHO READS IT: every wide build (`cargo test --no-run`, `cargo check`) of a tree a task holds. A build that found nothing cost 14% more
// CPU (`docs/process/RUST_BUILD_SETTINGS/measurements/2026-12-25/standalone-s158-shared-cache/results.md`), so the crates the task
// changed, and those built on them, are compiled past it ([`own_crates`]): no other tree has them. A changed test file is no change of
// its library. A build that runs its tests has no wrapper, which they would read as theirs; nor has a tree no task holds, but for
// promotion's second tree, where `develop` is asked a failed test (S2216): it changes no crate, so all of it is asked of the cache.
//
// ONE PATH IN EVERY TREE'S LIBRARIES (S1572): the key of a crate holds the bytes of the libraries it is built on, and a library names
// the files it came from, so two trees' libraries differed. Every compile of such a tree goes through [`WRAPPER`], which has the compiler
// write `.` for the tree and `./target` for its target directory. EVERY one: a crate built alone, a lint and a tool made from the
// tests' libraries (`karo-gate.sh`, `karo-guard.sh`) too. Until S1947 those three went without it, and 17 to 74% of the libraries six
// trees had compiled since held their tree's path. A target directory older than that is given up once, as a run begins
// ([`Shared::began`]): its fingerprints, so that cargo builds all of it again in place, and the short lane's keys, which say it stands.
//
// ONE KEY WHOEVER ASKS: sccache keys a crate by every `CARGO_` variable, and cargo marks the crates a call names
// (`CARGO_PRIMARY_PACKAGE`, `CARGO_SBOM_PATH`), so a library filled by its name was missed by each build that only depends on it: 35 of
// 76 served, every library the same bytes (S1947's trial). The wrapper takes those of the call out ([`UNKEYED`]) where the cache is asked.
//
// A TOOL A BUILDER BUILDS READS IT TOO ([`TOOL`]): the two launchers ask this step for the settings of their one cargo call before it,
// and for its end after it. 121 such builds took 213 minutes in the builders' trees on 2026-12-26 from 08:00Z to 15:30Z, most of it on
// libraries another tree had compiled.
//
// THE COMPILER TOKENS: `SCCACHE_CLIENT_SIDE` compiles in the wrapper cargo started, so a compile is cargo's own descendant, holds the
// token cargo took for it, names the build's fifo and ends with the build. The server only reads and writes the cache.
//
// ONE SERVER A RUN, on a socket of its own, started by the first build that asks once it holds its place (0.04 s) and stopped as the
// run ends: so its counts are the run's alone, written as one `Phase` line ([`STEP`], `hits` and `misses`, and `cpu`, what the server used). A task's are of the crates it did
// not change, so `hits` of the two is the share of them served. Where the cache is not installed or does not start, a build is a plain one.
// A run stopped by a signal stops no server: the next to start one ends it (`cache_servers.rs`).
//
// WHICH CRATES WERE SERVED (S2005): those counts name no crate, and the cache names one only in a log (any `SCCACHE_LOG`, `off` too, has its server compile and not
// the wrapper: tried 2026-12-26). So the wrapper marks a unit as served, in its fingerprint's directory, before it asks the cache, and hands the cache [`COMPILER`],
// which takes the mark away as it compiles: a crate served is one whose compiler never ran. `rustc_base`'s `why.rs` reads the mark. The key
// of a crate is the same by that name of the compiler as by its own (one crate asked by five names of it, one key, 2026-12-26).
//
// WHAT THE CACHE HOLDS (S2033): [`LIMIT`], past which it drops the entry whose file is oldest. A read leaves that file's time as it was, so
// a library served all day went a day after its compile, before one nobody had asked for since. So promotion, before its server reads the
// files' times, gives each entry read since it was written the time of that read ([`used`]), and once more as its run ends.
//
// WHAT THE CACHE MAY HAVE DROPPED (S2045): it names no crate it holds, but it drops the longest unread first, so nothing read later than
// the oldest entry it still has is gone. `fill.rs` asks it again for each library last asked for before that ([`edge`]).
//
// Back-out: `echo off > ~/.cache/karo-build-slots/shared-build`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{Duration, SystemTime};

use karo_base::untracked;
use karo_gate_rustc_base::why::SERVED;
use karo_os::tempdir::TempDir;
use karo_text::builder_pool;
use serde_json::{json, Value};

use super::kept::{alone, built_from, rel_dir};
use super::run::{run, Ran};
use super::{cache_servers, changed, cover, crates, given_back, start, Reply, World};

pub(super) const STEP: &str = "shared-build";
// The back-out's file, beside the build slots.
pub(super) const FILE: &str = "shared-build";
// The compiler wrapper of every such compile, in the target directory; it runs the cache where [`CACHE`] names one, but for a crate of [`OWN`].
pub(super) const WRAPPER: &str = "one-path.sh";
// What the wrapper names to the cache as the compiler, beside it in the target directory: it runs the true one. A target directory of
// 2026-12-25 may hold a file `one-path`, so that is no name for its directory.
const COMPILER: &str = "cache-compiler/rustc";
const CACHE: &str = "KARO_COMPILE_CACHE";
const OWN: &str = "KARO_OWN_CRATES";
// `tool-cache on` prints the settings of a cargo build the caller makes itself, a line each, its server left running; `tool-cache off
// <socket>` stops that server and writes the build's counts. The kept program answers, so a launcher does without where it says nothing.
pub(super) const TOOL: &str = "tool-cache";
const SOCKET: &str = "SCCACHE_SERVER_UDS";
// What cargo says of its own call, not of the crate, which the cache would put in the key ([`WRAPPER`]).
const UNKEYED: &str = "CARGO_PRIMARY_PACKAGE CARGO_SBOM_PATH CARGO_LOG CARGO_HOME";
// Left in a target directory once everything in it is compiled through the wrapper.
pub(super) const ONE_PATH: &str = "one-path-everywhere";
const PIN: &str = include_str!("../../../../../../scripts/container/sccache.pin");
// The seconds a server with nothing asked of it lives, where a killed run left it: past the longest single compile (GUESS).
const IDLE: &str = "1800";
// The size the cache is kept to, in sccache's words. Its own default, 10 GiB, was full with 21 hours of entries; the busiest hour stored
// 766 MB, so this holds a day of such hours (2026-12-26, with 41 GB free on the disk).
const LIMIT: &str = "20G";
// PROCESS: RUST_BUILD_SETTINGS.unchanged_from_cache
// The bytes past which the cache may have begun to drop: nine tenths of [`LIMIT`] (GUESS), more than any one build stores.
const FULL: u64 = 18 << 30;
// PROCESS: RUST_BUILD_SETTINGS.unchanged_from_cache
// How long before its turn to be dropped an entry of a full cache is asked for again: past the longest run (GUESS), since a server
// started before the asking goes on dropping by the older times.
const AHEAD: Duration = Duration::from_secs(2 * 3600);

// A run's use of the shared cache: none; or a task's, or one of promotion's two trees'.
#[derive(Default)]
pub(super) struct Shared {
    cache: Option<Cache>,
}

struct Cache {
    exe: PathBuf,
    // Where the processes are read from (`/proc`).
    proc: PathBuf,
    dir: PathBuf,
    // Whether the tree is promotion's, which fills it.
    promotion: bool,
    // The task whose change the tree holds, and since when; neither of promotion's trees holds one.
    task: Option<String>,
    own: OnceLock<String>,
    server: OnceLock<Option<Server>>,
}

struct Server {
    // The directory of its socket, and what removes it where this run began the server.
    dir: PathBuf,
    held: Option<TempDir>,
    // The time of a file made at its start, never the clock's: the libraries' files are held against it, and a file's time is the
    // kernel's tick, up to some milliseconds behind the clock.
    began: SystemTime,
}

// The entries of the cache at `dir`, each with its size, its last read and its file's time; an entry gone meanwhile is passed over.
fn entries(dir: &Path) -> impl Iterator<Item = (PathBuf, u64, SystemTime, SystemTime)> {
    let within = |dir: PathBuf| std::fs::read_dir(dir).into_iter().flatten().flatten();
    // an entry stands two directories down, by the first two letters of its key
    within(dir.to_owned())
        .flat_map(move |d| within(d.path()))
        .flat_map(move |d| within(d.path()))
        .filter_map(|e| {
            let m = e.metadata().ok()?;
            Some((e.path(), m.len(), m.accessed().ok()?, m.modified().ok()?))
        })
}

// Each entry of the cache at `dir` read since its file's time given the time of that read. The system keeps a file's first read after
// its time, and one a day after that, which is enough for a cache of more than a day.
fn used(dir: &Path) {
    for (entry, _, read, written) in entries(dir) {
        if read > written {
            let _ = std::fs::File::open(entry).and_then(|f| f.set_modified(read));
        }
    }
}

// The time before which a crate last asked of the cache at `dir` may be gone from it: its oldest entry's, and [`AHEAD`] more once it holds
// `full` bytes. An empty cache has nothing, so now.
fn edge(dir: &Path, full: u64) -> SystemTime {
    let (mut size, mut oldest) = (0, None);
    for (_, len, read, written) in entries(dir) {
        let last = read.max(written);
        size += len;
        oldest = Some(oldest.map_or(last, |o: SystemTime| o.min(last)));
    }
    match oldest {
        None => SystemTime::now(),
        Some(oldest) if size >= full => oldest + AHEAD,
        Some(oldest) => oldest,
    }
}

// The version `text`, the pin's, names.
pub(super) fn version(text: &str) -> &str {
    text.lines()
        .find_map(|l| l.strip_prefix("SCCACHE_VERSION="))
        .unwrap_or_default()
}

// Who holds `tree`, by the registry under `common`, where its builds have the cache: a task, or promotion, of either of its trees.
fn holder(common: &Path, tree: &Path) -> Option<builder_pool::Tree> {
    let has = |t: &builder_pool::Tree| t.check() || t.check_develop() || !t.reserved();
    builder_pool::read_all(common)
        .into_iter()
        .find(|t| t.tree == tree && !t.free() && has(t))
}

// The packages a task's change leaves no other tree to have compiled, by name: those with a file changed since the tree's start, a test
// file apart, and every one built on them. A text a crate compiles in from outside it is passed over: that crate is looked for in vain.
pub(super) fn own_crates(root: &Path) -> String {
    let Ok((files, _)) = changed::delta(root, "test", &start::base_of(root)) else {
        return String::new();
    };
    let all = crates(root, &[]);
    let dirs: Vec<String> = all.iter().map(|m| rel_dir(m, root)).collect();
    // the gate's `crates/*` stand inside the binary's, so a file is its nearest crate's
    let nearest = |f: &String| {
        let holds = (0..all.len()).filter(|i| f.starts_with(&dirs[*i]));
        holds.max_by_key(|i| dirs[*i].len())
    };
    let mut own: BTreeSet<&PathBuf> = files
        .iter()
        .filter(|f| !given_back::of_tests(f))
        .filter_map(nearest)
        .map(|i| &all[i])
        .collect();
    if own.is_empty() {
        return String::new();
    }
    let below: Vec<Vec<PathBuf>> = all
        .iter()
        .map(|m| built_from(root, m, &all, false))
        .collect();
    loop {
        let had = own.len();
        for (m, below) in all.iter().zip(&below) {
            if below.iter().any(|b| own.contains(b)) {
                own.insert(m);
            }
        }
        if own.len() == had {
            break;
        }
    }
    let names: Vec<String> = own.iter().filter_map(|m| cover::package_name(m)).collect();
    names.join(" ")
}

impl Shared {
    // What a run of `tree` has: the cache under `home`, where [`holder`] finds one. `proc` is where the machine's processes are read.
    pub(super) fn of(tree: &Path, slots: &Path, home: &Path, proc: &Path) -> Self {
        let off = std::fs::read_to_string(slots.join(FILE)).is_ok_and(|w| w.trim() == "off");
        let base = home.join(".cache/karo-sccache");
        let exe = base.join(version(PIN)).join("sccache");
        if off || !exe.is_file() {
            return Self::default();
        }
        let common = karo_text::layout::common_dir(tree);
        let holder = common.and_then(|common| holder(&common, tree));
        Self {
            cache: holder.map(|t| Cache {
                exe,
                proc: proc.to_owned(),
                dir: base.join("cache"),
                promotion: t.check(),
                task: (!t.reserved()).then(|| format!("{t:?}")),
                own: OnceLock::new(),
                server: OnceLock::new(),
            }),
        }
    }

    // The run's start, before it reads or builds anything: a target directory with libraries compiled past the wrapper is given up, and in
    // a task's tree each library the cache has and the tree a copy of its own (`given_back.rs`). Not later: a key read before it would tell
    // a crate of nothing to compile, and all of it would compile there one at a time.
    pub(super) fn began(&self, world: &World) {
        self.began_with_wrapper(world);
        if let Some(cache) = self.cache.as_ref().filter(|c| !c.promotion) {
            let own = || cache.own(world).to_owned();
            given_back::given_back(world, &cache.notes(), cache.task.as_deref(), &own);
        }
    }

    // The part of [`Self::began`] a target directory older than the wrapper needs, once.
    fn began_with_wrapper(&self, world: &World) {
        let done = world.target.join(ONE_PATH);
        if self.cache.is_none() || done.exists() || one_path(&world.root, &world.target).is_none() {
            return;
        }
        for made in ["debug/.fingerprint", alone::DIR] {
            let _ = std::fs::remove_dir_all(world.target.join(made));
        }
        let _ = std::fs::write(done, "");
    }

    // The wrapper put in `env` for the call `args` of `world`'s tree, where the tree has the cache and the call only compiles: one path
    // in what it writes, and nothing looked for. Whether it was put there.
    pub(super) fn one_path(
        &self,
        world: &World,
        args: &[String],
        env: &mut BTreeMap<String, String>,
    ) -> bool {
        let lints = args.first().is_some_and(|a| a == "clippy");
        if self.cache.is_none() || !(builds(args) || lints) {
            return false;
        }
        let Some(wrapper) = one_path(&world.root, &world.target) else {
            return false;
        };
        env.insert("RUSTC_WRAPPER".to_owned(), wrapper.display().to_string());
        true
    }

    // [`Self::one_path`], and the cache with it where the call is a build and no lint.
    pub(super) fn wrap(&self, world: &World, args: &[String], env: &mut BTreeMap<String, String>) {
        let Some(cache) = self.cache.as_ref().filter(|_| {
            // both are asked: a lint has the wrapper alone
            self.one_path(world, args, env) && builds(args)
        }) else {
            return;
        };
        if let Some(server) = cache.server.get_or_init(|| cache.start()) {
            env.extend(cache.settings(server));
            env.extend(for_tree(&world.root, &world.target));
            env.insert(CACHE.to_owned(), cache.exe.display().to_string());
            env.insert(OWN.to_owned(), cache.own(world).to_owned());
        }
    }

    // Since when promotion's run has written what it compiled to the cache; none for a task's run, or one with no server.
    pub(super) fn filling(&self) -> Option<SystemTime> {
        let cache = self.cache.as_ref().filter(|c| c.promotion)?;
        let server = cache.server.get_or_init(|| cache.start());
        server.as_ref().map(|s| s.began)
    }

    // The time before which a library promotion last asked for may be gone from the cache ([`edge`]); none for a run [`Self::filling`]
    // answers none for.
    pub(super) fn edge(&self) -> Option<SystemTime> {
        let cache = self.cache.as_ref().filter(|c| c.promotion)?;
        Some(edge(&cache.dir, FULL))
    }

    // The libraries whose files `standing` names noted as standing in the cache, by promotion's run, where `edge` is [`Self::edge`]'s.
    pub(super) fn noted<'a>(
        &self,
        world: &World,
        standing: impl Iterator<Item = &'a String>,
        edge: SystemTime,
    ) {
        if let Some(cache) = &self.cache {
            given_back::noted(&cache.notes(), &world.root, standing, edge);
        }
    }

    // The run's end: its server stopped and its counts written, and what promotion read marked as read. Nothing where no build asked.
    pub(super) fn ended(&self, world: &World) {
        let Some(cache) = &self.cache else { return };
        let Some(Some(server)) = cache.server.get() else {
            return;
        };
        let (said, cpu) = super::phase::stretch(world, "cache-stop", &[], || {
            let said = cache.ask(server, &["--show-stats", "--stats-format", "json"]);
            let cpu = cache.used(server);
            cache.ask(server, &["--stop-server"]);
            if cache.promotion {
                used(&cache.dir);
            }
            (said, cpu)
        });
        let (hits, misses) = counts(&said.stdout);
        let fields = [("hits", hits), ("misses", misses)];
        let fields = fields.map(|(k, n)| (k.to_owned(), json!(n)));
        let cpu = cpu.map(|s| ("cpu".to_owned(), json!(s)));
        let ran = (server.began, said.code);
        super::phase::wrote_with(world, STEP, ran, fields.into_iter().chain(cpu).collect());
    }
}

// The step [`TOOL`] with `words` after it, for `world`'s tree, whose cache is `shared`. Nothing is said of a target directory no run of
// the checks has begun in: what stands there was compiled past the wrapper.
pub(super) fn tool(world: &World, mut shared: Shared, words: &[String]) -> Reply {
    let mut stdout = String::new();
    match words {
        [on] if on == "on" && world.target.join(ONE_PATH).exists() => {
            let mut env = BTreeMap::new();
            shared.wrap(world, &["build".to_owned()], &mut env);
            stdout = env.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
            // the server outlives this process, and so must its socket
            let server = shared.cache.as_mut().and_then(|c| c.server.take());
            if let Some(held) = server.flatten().and_then(|s| s.held) {
                let _ = held.keep();
            }
        }
        [off, socket] if off == "off" => {
            let at = Path::new(socket);
            let began = std::fs::metadata(at).and_then(|m| m.modified());
            if let (Some(cache), Some(dir), Ok(began)) = (&shared.cache, at.parent(), began) {
                let dir = dir.to_owned();
                let server = Server {
                    dir: dir.clone(),
                    held: None,
                    began,
                };
                let _ = cache.server.set(Some(server));
                shared.ended(world);
                let _ = std::fs::remove_dir_all(dir);
            }
        }
        _ => {}
    }
    Reply {
        stdout,
        stderr: String::new(),
        code: 0,
    }
}

// The wrapper of `root`'s compiles in `target`, and [`COMPILER`] beside it, each written where it is not there as it should be. None where
// one cannot be written: those compiles are plain ones.
fn one_path(root: &Path, target: &Path) -> Option<PathBuf> {
    let (at, compiler) = (target.join(WRAPPER), target.join(COMPILER));
    script(&compiler, COMPILES)?;
    let (tree, built, compiler) = (root.display(), target.display(), compiler.display());
    const ASKED: &str = given_back::ASKED;
    let text = format!(
        r#"#!/bin/sh
case " ${OWN} " in *" $CARGO_PKG_NAME "*) {CACHE}= ;; esac
if [ -n "${CACHE}" ]; then
  unset {UNKEYED}
  out= unit= was=
  for a; do
    case "$was $a" in
      "--out-dir "*) out=${{a%/*}} ;;
      "-C extra-filename="*) unit=${{a#extra-filename=}} ;;
    esac
    was=$a
  done
  made=$out/.fingerprint/$CARGO_PKG_NAME$unit
  if [ -n "$unit" ] && [ -d "$made" ] && echo > "$made/{ASKED}" && echo > "$made/{SERVED}"; then
    export KARO_SERVED="$made/{SERVED}" KARO_RUSTC="$1"
    shift
    set -- '{compiler}' "$@"
  fi
fi
exec ${CACHE} "$@" '--remap-path-prefix={tree}=.' '--remap-path-prefix={built}=./target'
"#
    );
    script(&at, &text)?;
    Some(at)
}

// The compiler as the cache runs it. It is asked more than to compile (its version, the files a crate reads, the names of what it would
// write), and only a call that writes a library, a program or its metadata is a compile.
const COMPILES: &str = r#"#!/bin/sh
made= was=
for a; do
  case "$was=$a" in
    --print=* | *=--print=*) made=; break ;;
    --emit=*link* | --emit=*metadata* | *=--emit=*link* | *=--emit=*metadata*) made=1 ;;
  esac
  was=$a
done
[ -z "$made" ] || rm -f "$KARO_SERVED"
exec "$KARO_RUSTC" "$@"
"#;

// The program `text` at `at`, written where it is not there already.
fn script(at: &Path, text: &str) -> Option<()> {
    if std::fs::read_to_string(at).ok().as_deref() != Some(text) {
        std::fs::create_dir_all(at.parent()?).ok()?;
        std::fs::write(at, text).ok()?;
        std::fs::set_permissions(at, std::os::unix::fs::PermissionsExt::from_mode(0o755)).ok()?;
    }
    Some(())
}

// Whether the cargo call `args` only compiles: a call that runs tests too would hand them the wrapper.
fn builds(args: &[String]) -> bool {
    match args.first().map(String::as_str) {
        Some("test") => args.iter().any(|a| a == "--no-run"),
        word => matches!(word, Some("check" | "build")),
    }
}

// The settings that let one tree be served another's compiles and keep it sound: the paths of the tree and its target directory, which
// the wrapper's own words hold, are out of the key, but for a crate that has one compiled in, which stays its tree's own. Without the last a tree was served a library that read another
// tree's files.
fn for_tree(root: &Path, target: &Path) -> [(String, String); 3] {
    [
        ("SCCACHE_ALLOW_INCREMENTAL", "cache".to_owned()),
        (
            "SCCACHE_BASEDIRS",
            format!("{}:{}", root.display(), target.display()),
        ),
        (
            "SCCACHE_BASEDIRS_VERBATIM_ENV_DEPS",
            "CARGO_MANIFEST_DIR,CARGO_MANIFEST_PATH,OUT_DIR".to_owned(),
        ),
    ]
    .map(|(k, v)| (k.to_owned(), v))
}

// The Rust compiles served and not served, of the server's statistics.
fn counts(json: &str) -> (u64, u64) {
    let read: Value = serde_json::from_str(json).unwrap_or_default();
    let of = |name: &str| read["stats"][name]["counts"]["Rust"].as_u64();
    let [hits, misses] = ["cache_hits", "cache_misses"].map(|n| of(n).unwrap_or(0));
    (hits, misses)
}

impl Cache {
    // The notes of what stands in it (`given_back.rs`), beside it.
    fn notes(&self) -> PathBuf {
        self.dir.with_file_name("stands")
    }

    // The names of the crates of `world`'s tree that are its task's own ([`own_crates`]), read once a run and only where something asks, of
    // the tree as the checks before this run read it, where they did; promotion's trees have none.
    fn own(&self, world: &World) -> &str {
        let read = || {
            untracked::given(&world.root.var(super::reaching::TREE), || {
                own_crates(&world.root)
            })
        };
        self.own.get_or_init(|| match self.task {
            Some(_) => read(),
            None => String::new(),
        })
    }

    // What the server and each compile are told of the cache. A server gone mid-build leaves its compiles plain ones.
    fn settings(&self, server: &Server) -> BTreeMap<String, String> {
        let socket = server.dir.join("socket");
        [
            ("SCCACHE_DIR", self.dir.display().to_string()),
            ("SCCACHE_CACHE_SIZE", LIMIT.to_owned()),
            (SOCKET, socket.display().to_string()),
            ("SCCACHE_CLIENT_SIDE", "1".to_owned()),
            ("SCCACHE_IGNORE_SERVER_IO_ERROR", "1".to_owned()),
            ("SCCACHE_IDLE_TIMEOUT", IDLE.to_owned()),
        ]
        .map(|(k, v)| (k.to_owned(), v))
        .into()
    }

    fn ask(&self, server: &Server, words: &[&str]) -> Ran {
        let exe = self.exe.display().to_string();
        run(&exe, &super::own(words), &self.settings(server))
    }

    // The processor seconds the server has used, reading and writing the cache: the compiles are not its own. None where it is not found.
    fn used(&self, server: &Server) -> Option<f64> {
        let at = server.dir.join("socket");
        let pid = cache_servers::serving(&self.proc, SOCKET, &at).pop()?;
        super::spent::of(&self.proc.join(pid.to_string()).join("stat"))
    }

    fn start(&self) -> Option<Server> {
        cache_servers::end_stranded(&self.proc, SOCKET);
        if self.promotion {
            used(&self.dir);
        }
        let held = TempDir::new("shared-build");
        let made = std::fs::metadata(held.path()).and_then(|m| m.modified());
        let server = Server {
            dir: held.path().to_owned(),
            held: Some(held),
            began: made.unwrap_or_else(|_| SystemTime::now()),
        };
        let ran = cache_servers::started(&self.proc, &self.exe, &self.settings(&server), SOCKET);
        if ran.code == 0 {
            return Some(server);
        }
        eprintln!(
            "rust-checks: the shared compiler cache did not start, so this build is a plain one: {}",
            ran.stderr.trim()
        );
        None
    }
}
