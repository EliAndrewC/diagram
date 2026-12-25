// PROCESS: RUST_BUILD_SETTINGS.first_build_shared
// A TASK'S FIRST BUILD FROM THE OTHER TREES' (a trial, S1527). Each tree has a target directory of its own, so a task that takes a newer
// staging compiles crates another tree has compiled at the same content. For that build alone, cargo is given a compiler wrapper
// (`RUSTC_WRAPPER`, sccache, pinned in `scripts/container/sccache.pin`) over one cache for all trees. A build served so took 61% less
// CPU; one that found nothing, 14% more, which is why no later build has it
// (`docs/records/measurements/2026-12-25/standalone-s158-shared-cache/results.md`).
//
// WHICH BUILD: a wide one (`cargo test --no-run`, `cargo check`) of the first run that makes one since the task took its pool tree, by
// the registry's `since`. That run writes the `since` to [`MARK`] in the target directory as it ends, so one killed leaves the next
// first. A tree no task holds has none (a free one, the lane's, the correctness tier's); nor does a build that runs its tests, which
// would read the wrapper as theirs. Cargo does not count the wrapper as a change, so the builds after it compile nothing again.
//
// THE COMPILER TOKENS: `SCCACHE_CLIENT_SIDE` compiles in the wrapper cargo started, so a compile is cargo's own descendant, holds the
// token cargo took for it, names the build's fifo and ends with the build. The server only reads and writes the cache.
//
// ONE SERVER A RUN, on a socket of its own, started by the first build that asks once it holds its place (a server reads the cache's
// listing once, as it starts) and stopped as the run ends: so its counts are the run's alone, written as one `Phase` line ([`STEP`],
// `hits` and `misses`), by which the trial is judged. Where it is not installed or does not start, the build is a plain one.
//
// Back-out: `echo off > ~/.cache/l7r-build-slots/shared-build`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::SystemTime;

use l7r_base::builder_pool;
use l7r_base::tempdir::TempDir;
use serde_json::{json, Value};

use super::run::{run, Ran};
use super::World;

pub(super) const STEP: &str = "shared-build";
// The back-out's file, beside the build slots.
pub(super) const FILE: &str = "shared-build";
// The `since` of the last task whose first build this target directory has had.
pub(super) const MARK: &str = "shared-build.json";
const PIN: &str = include_str!("../../../../../../scripts/container/sccache.pin");
// The seconds a server with nothing asked of it lives, where a killed run left it: past the longest single compile (GUESS).
const IDLE: &str = "1800";

// A run's use of the shared cache: none, or what its first build starts.
#[derive(Default)]
pub(super) struct Shared(Option<First>);

struct First {
    exe: PathBuf,
    cache: PathBuf,
    since: String,
    mark: PathBuf,
    server: OnceLock<Option<Server>>,
}

struct Server {
    dir: TempDir,
    began: SystemTime,
}

// The version `text`, the pin's, names.
pub(super) fn version(text: &str) -> &str {
    text.lines()
        .find_map(|l| l.strip_prefix("SCCACHE_VERSION="))
        .unwrap_or_default()
}

// Since when `tree` is held by a task, by the registry under `common`.
fn taken(common: &Path, tree: &Path) -> Option<String> {
    builder_pool::read(common)
        .into_iter()
        .find(|t| t.tree == tree && !t.free() && !t.lane() && !t.check())
        .map(|t| t.since)
}

impl Shared {
    // What a run of `tree`, building in `target`, has: the cache under `home` where this is its task's first build.
    pub(super) fn of(tree: &Path, target: &Path, slots: &Path, home: &Path) -> Self {
        let off = std::fs::read_to_string(slots.join(FILE)).is_ok_and(|w| w.trim() == "off");
        let base = home.join(".cache/l7r-sccache");
        let exe = base.join(version(PIN)).join("sccache");
        if off || !exe.is_file() {
            return Self::default();
        }
        let mark = target.join(MARK);
        let since = l7r_base::layout::common_dir(tree).and_then(|common| taken(&common, tree));
        let had = std::fs::read_to_string(&mark).unwrap_or_default();
        Self(since.filter(|s| *s != had).map(|since| First {
            exe,
            cache: base.join("cache"),
            since,
            mark,
            server: OnceLock::new(),
        }))
    }

    // The cache put in `env` for the wide build `args` of `world`'s tree, where this run has it.
    pub(super) fn wrap(&self, world: &World, args: &[String], env: &mut BTreeMap<String, String>) {
        let Some(first) = self.0.as_ref().filter(|_| builds(args)) else {
            return;
        };
        if let Some(server) = first.server.get_or_init(|| first.start()) {
            env.extend(first.settings(server));
            env.extend(for_tree(&world.root));
            env.insert("RUSTC_WRAPPER".to_owned(), first.exe.display().to_string());
        }
    }

    // The run's end: its server stopped, its counts written and its task's first build marked as had. Nothing where no build asked.
    pub(super) fn ended(&self, world: &World) {
        let Some(first) = &self.0 else { return };
        let Some(Some(server)) = first.server.get() else {
            return;
        };
        let said = first.ask(server, &["--show-stats", "--stats-format", "json"]);
        first.ask(server, &["--stop-server"]);
        let (hits, misses) = counts(&said.stdout);
        let fields = [("hits", hits), ("misses", misses)];
        let fields = fields.map(|(k, n)| (k.to_owned(), json!(n)));
        let ran = (server.began, said.code);
        super::phase::wrote_with(world, STEP, ran, fields.into_iter().collect());
        let _ = std::fs::write(&first.mark, &first.since);
    }
}

// Whether the cargo call `args` only compiles: a call that runs tests too would hand them the wrapper.
fn builds(args: &[String]) -> bool {
    match args.first().map(String::as_str) {
        Some("test") => args.iter().any(|a| a == "--no-run"),
        word => word == Some("check"),
    }
}

// The settings that let one tree be served another's compiles and keep it sound: the tree's own path is out of the key, but for a
// crate that has its path compiled in, which stays its tree's own. Without the last a tree was served a library that read another
// tree's files.
fn for_tree(root: &Path) -> [(String, String); 3] {
    [
        ("SCCACHE_ALLOW_INCREMENTAL", "cache".to_owned()),
        ("SCCACHE_BASEDIRS", root.display().to_string()),
        (
            "SCCACHE_BASEDIRS_VERBATIM_ENV_DEPS",
            "CARGO_MANIFEST_DIR,CARGO_MANIFEST_PATH".to_owned(),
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

impl First {
    // What the server and each compile are told of the cache. A server gone mid-build leaves its compiles plain ones.
    fn settings(&self, server: &Server) -> BTreeMap<String, String> {
        let socket = server.dir.join("socket");
        [
            ("SCCACHE_DIR", self.cache.display().to_string()),
            ("SCCACHE_SERVER_UDS", socket.display().to_string()),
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

    fn start(&self) -> Option<Server> {
        let server = Server {
            dir: TempDir::new("shared-build"),
            began: SystemTime::now(),
        };
        let ran = self.ask(&server, &["--start-server"]);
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
