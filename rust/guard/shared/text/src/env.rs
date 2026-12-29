// The process environment as the shared crates' callers read it. A program reads the process's own; a test reads a map of the
// test's own thread, empty until the test names a variable. So what a session has exported (`KARO_FEATURE_DIRECTORY`, say) never
// reaches a test, and a test that names a variable never races another. Four variables are exceptions: `HOME` is the process's
// where the test names none, because a test's world is built under the real home and temp directory; the guard log's
// `GUARD_LOG_DIR` falls back to the process's, the crate's shared log (`log::dir`); and `CLONE_SESSIONS_DIR` and `KARO_TOOLS_DIR` are each a
// directory that does not exist where the test names neither it nor `HOME` ([`NO_SESSIONS`], [`NO_TOOLS`]).
//
// TOLD AT RUN TIME, BY NO FEATURE (S1867): a program's `main` says first that it is one ([`started`]), and [`real`] takes any other
// process for a test, so one build of the shared crates serves the guard's tests, the gate's and every program. Where the file stands
// says nothing: a test program copied out of cargo's `deps/` was taken for a program and wrote its fixtures to the live guard log
// (S1123). A program that did not say so would read an empty environment and judge by none of its settings, so `check tree-scans`
// (`feature-sets`) refuses one.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

thread_local! {
    // The tests' environment: each test thread its own, so a test that names a variable never races another.
    pub static VARS: RefCell<HashMap<String, String>> = RefCell::default();
    static AS_PROGRAM: Cell<bool> = const { Cell::new(false) };
}

static STARTED: AtomicBool = AtomicBool::new(false);

// Said first by the `main` of every program that links this crate (the gate's by `karo_gate_core::program::started`): this process is no
// test.
pub fn started() {
    STARTED.store(true, Ordering::Relaxed);
}

// Whether this process is a program, and no test.
#[must_use]
pub fn real() -> bool {
    STARTED.load(Ordering::Relaxed) || AS_PROGRAM.with(Cell::get)
}

// `f` run as a program runs it, on this thread only.
pub fn as_program<R>(f: impl FnOnce() -> R) -> R {
    AS_PROGRAM.with(|a| a.set(true));
    let out = f();
    AS_PROGRAM.with(|a| a.set(false));
    out
}

// An environment variable, None where unset or not text (`std::env::var(name).ok()`); in a test, of its thread's own map ([`held`]).
#[must_use]
pub fn opt(name: &str) -> Option<String> {
    if !real() {
        return held(name);
    }
    std::env::var(name).ok()
}

// The sessions directory of a test that names none: no such directory. The real home's holds a file for each session of the machine, a
// hundred and more, and a test that asked a session's name parsed every one of them and could be answered by one.
pub const NO_SESSIONS: &str = "/nonexistent/karo-test-sessions";

// The shared tools' directory of a test that names none: no such directory. The real home's is written anew at each build of develop, at any
// moment of a test: eleven tests of the kept ranking failed at once when one ended beside them (S2712).
pub const NO_TOOLS: &str = "/nonexistent/karo-test-tools";

// An environment variable, read from the test thread's own map; `HOME`, where the test names none, the process's, and
// `CLONE_SESSIONS_DIR` and `KARO_TOOLS_DIR`, where it names neither the variable nor `HOME`, [`NO_SESSIONS`] and [`NO_TOOLS`].
fn held(name: &str) -> Option<String> {
    let named = |n: &str| VARS.with(|v| v.borrow().get(n).cloned());
    named(name).or_else(|| match name {
        "HOME" => std::env::var(name).ok(),
        "CLONE_SESSIONS_DIR" if named("HOME").is_none() => Some(NO_SESSIONS.to_owned()),
        "KARO_TOOLS_DIR" if named("HOME").is_none() => Some(NO_TOOLS.to_owned()),
        _ => None,
    })
}

// An environment variable, "" where unset or not text.
#[must_use]
pub fn var(name: &str) -> String {
    opt(name).unwrap_or_default()
}

// A test names a variable in its own thread's environment.
pub fn set(name: &str, value: impl AsRef<std::ffi::OsStr>) {
    let value = value.as_ref().to_string_lossy().into_owned();
    VARS.with(|v| v.borrow_mut().insert(name.to_owned(), value));
}

// A test drops a variable from its own thread's environment.
pub fn unset(name: &str) {
    VARS.with(|v| v.borrow_mut().remove(name));
}

// An environment reader, as the guards' `_in` functions take one: [`opt`] for a real run, [`Rooted::reader`] for a root that
// carries its own.
pub type Reader = dyn Fn(&str) -> Option<String> + Send + Sync;

// A tree's root and the environment read beside it, carried together. A gate crate hands [`Rooted::reader`] to each guard
// function it calls, so that its tests, which the thread's map above does not reach, read an environment of their own and never
// what the session exported, and no test changes the process's. It derefs to the root, so a `&Rooted` goes wherever a `&Path`
// does.
#[derive(Clone)]
pub struct Rooted {
    path: std::path::PathBuf,
    env: std::sync::Arc<Reader>,
}

impl Rooted {
    // `path` read with the process's environment ([`opt`]): a real run's.
    #[must_use]
    pub fn process(path: impl Into<std::path::PathBuf>) -> Self {
        Self {
            path: path.into(),
            env: std::sync::Arc::new(opt),
        }
    }

    // `path` read with `vars` alone, a test's own environment; `HOME`, where it names none, is the process's, as in the test
    // build's map.
    #[must_use]
    pub fn with(path: impl Into<std::path::PathBuf>, vars: &[(&str, &str)]) -> Self {
        let map: std::collections::HashMap<String, String> = vars
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        let env = move |name: &str| {
            map.get(name)
                .cloned()
                .or_else(|| (name == "HOME").then(|| std::env::var(name).ok()).flatten())
        };
        Self {
            path: path.into(),
            env: std::sync::Arc::new(env),
        }
    }

    // Another root read with this one's environment (a worktree, a clone, a fixture's subdirectory).
    #[must_use]
    pub fn at(&self, path: impl Into<std::path::PathBuf>) -> Self {
        Self {
            path: path.into(),
            env: std::sync::Arc::clone(&self.env),
        }
    }

    // The root.
    #[must_use]
    pub fn path(&self) -> &std::path::Path {
        &self.path
    }

    // The environment, for a guard `_in` function.
    pub fn reader(&self) -> &Reader {
        &*self.env
    }

    // A variable of this environment, None where unset.
    #[must_use]
    pub fn opt(&self, name: &str) -> Option<String> {
        (self.env)(name)
    }

    // A variable of this environment, "" where unset.
    #[must_use]
    pub fn var(&self, name: &str) -> String {
        self.opt(name).unwrap_or_default()
    }
}

impl std::ops::Deref for Rooted {
    type Target = std::path::Path;
    fn deref(&self) -> &std::path::Path {
        &self.path
    }
}

impl AsRef<std::path::Path> for Rooted {
    fn as_ref(&self) -> &std::path::Path {
        &self.path
    }
}

impl std::fmt::Debug for Rooted {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Rooted").field(&self.path).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::{as_program, opt, real, set, started, unset, var, Rooted, NO_SESSIONS, NO_TOOLS};
    use std::path::Path;

    // The sessions directory of a test that names none is one that does not exist, never the real home's; a test that names a home,
    // or the directory, reads its own.
    #[test]
    fn a_test_reads_no_real_session() {
        assert_eq!(opt("CLONE_SESSIONS_DIR").as_deref(), Some(NO_SESSIONS));
        assert!(!Path::new(NO_SESSIONS).exists());
        set("HOME", "/h");
        assert_eq!(opt("CLONE_SESSIONS_DIR"), None);
        set("CLONE_SESSIONS_DIR", "/s");
        assert_eq!(opt("CLONE_SESSIONS_DIR").as_deref(), Some("/s"));
    }

    // Would catch: a test's verdict moved by a build of the real tools that ends beside it.
    #[test]
    fn a_test_reads_no_real_build_of_the_tools() {
        assert_eq!(opt("KARO_TOOLS_DIR").as_deref(), Some(NO_TOOLS));
        assert!(!Path::new(NO_TOOLS).exists());
        set("HOME", "/h");
        assert_eq!(opt("KARO_TOOLS_DIR"), None);
        set("KARO_TOOLS_DIR", "/t");
        assert_eq!(opt("KARO_TOOLS_DIR").as_deref(), Some("/t"));
    }

    // `HOME`, where the test names none, is the process's; a test that names it reads its own.
    #[test]
    fn home_is_the_processes_until_a_test_names_one() {
        assert_eq!(opt("HOME"), std::env::var("HOME").ok());
        set("HOME", "/h");
        assert_eq!(opt("HOME").as_deref(), Some("/h"));
        unset("HOME");
        assert_eq!(opt("HOME"), std::env::var("HOME").ok());
    }

    #[test]
    fn a_rooted_reads_its_own_environment_and_derefs_to_its_root() {
        let own = Rooted::with(
            "/r",
            &[("KARO_FEATURE_DIRECTORY", "specs/open/features/900-x")],
        );
        assert_eq!(
            own.opt("KARO_FEATURE_DIRECTORY").as_deref(),
            Some("specs/open/features/900-x")
        );
        assert_eq!(own.var("KARO_EVENTS_DIR"), "");
        assert_eq!(own.opt("HOME"), std::env::var("HOME").ok());
        assert_eq!(
            (own.reader())("KARO_FEATURE_DIRECTORY").as_deref(),
            Some("specs/open/features/900-x")
        );
        let there = own.at("/s");
        assert_eq!(
            (there.path(), there.join("a")),
            (Path::new("/s"), Path::new("/s/a").to_path_buf())
        );
        assert_eq!(
            there.var("KARO_FEATURE_DIRECTORY"),
            "specs/open/features/900-x"
        );
        let p: &Path = own.as_ref();
        assert_eq!(
            (p, format!("{own:?}")),
            (Path::new("/r"), "Rooted(\"/r\")".to_owned())
        );
        let proc = Rooted::process("/r");
        set("KARO_EVENTS_DIR", "/e");
        assert_eq!(proc.var("KARO_EVENTS_DIR"), "/e");
        unset("KARO_EVENTS_DIR");
        assert_eq!(proc.opt("KARO_EVENTS_DIR"), None);
    }

    // A program reads the process's environment, never the thread's map.
    #[test]
    fn a_program_built_as_the_tests_are_reads_the_processes_environment() {
        set("PATH", "/a/test's");
        set("KARO_S160_MAP_ONLY", "v");
        assert!(!real());
        assert_eq!(opt("PATH").as_deref(), Some("/a/test's"));
        let (told, path, map_only, sessions) = as_program(|| {
            (
                real(),
                opt("PATH"),
                opt("KARO_S160_MAP_ONLY"),
                opt("CLONE_SESSIONS_DIR"),
            )
        });
        assert!(told);
        assert_eq!(path, std::env::var("PATH").ok());
        assert_eq!(map_only, None);
        assert_ne!(sessions.as_deref(), Some(NO_SESSIONS));
        assert!(!real());
    }

    // What the guard's `main` says first holds for the whole process, so it is said in a child of this test binary.
    #[test]
    fn a_process_that_said_it_started_is_a_program_on_every_thread() {
        const CHILD: &str = "KARO_S160_STARTED_CHILD";
        if std::env::var_os(CHILD).is_some() {
            started();
            assert!(std::thread::spawn(real).join().unwrap());
            assert_eq!(opt(CHILD).as_deref(), Some("1"));
            return;
        }
        let ran = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "env::tests::a_process_that_said_it_started_is_a_program_on_every_thread",
            ])
            .env(CHILD, "1")
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&ran.stdout);
        assert!(ran.status.success() && said.contains("1 passed"), "{said}");
    }

    #[test]
    fn a_variable_unset_is_empty() {
        assert_eq!(var("KARO_T40_UNSET"), "");
        set("KARO_T40_UNSET", "v");
        assert_eq!(var("KARO_T40_UNSET"), "v");
    }
}
