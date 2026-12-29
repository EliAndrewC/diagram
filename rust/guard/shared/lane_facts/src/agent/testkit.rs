// The hook of a session, stood in for: the test thread's environment and a scratch `/proc` as Claude Code leaves them for a hook.
// The hook carries [`CHILD_ENV`] whatever its session; the session's own process carries it only where another started it.

use super::CHILD_ENV;
use karo_os::session::PROC_ENV;
use karo_os::tempdir::TempDir;

// PROCESS: NONE - The stand-in's `claude` process: a test's own id, past any the system gives.
const SESSION: u32 = 4_000_001;

// The stand-in, taken off the test thread's environment when dropped.
pub struct Hook {
    proc: TempDir,
}

// This process as a hook of a session: a `child` another session started, or the main one.
//
// # Panics
//
// Where the scratch directory cannot be written: a test's setup.
#[must_use]
pub fn hook(child: bool) -> Hook {
    let proc = TempDir::new("session-hook");
    let own = std::process::id();
    let env = if child {
        format!("HOME=/h\0{CHILD_ENV}=1\0")
    } else {
        "HOME=/h\0".to_owned()
    };
    for (pid, stat, env) in [
        (own, format!("{own} (karo-guard) S {SESSION} x"), ""),
        (SESSION, format!("{SESSION} (claude) S 1 x"), env.as_str()),
    ] {
        let at = proc.path().join(pid.to_string());
        std::fs::create_dir_all(&at).unwrap();
        std::fs::write(at.join("stat"), stat).unwrap();
        std::fs::write(at.join("environ"), env).unwrap();
    }
    karo_text::env::set(PROC_ENV, proc.path());
    karo_text::env::set(CHILD_ENV, "1");
    Hook { proc }
}

impl Hook {
    // The same environment, for a guard asked through a reader of its own.
    #[must_use]
    pub fn var(&self, name: &str) -> Option<String> {
        match name {
            CHILD_ENV => Some("1".to_owned()),
            PROC_ENV => Some(self.proc.path().display().to_string()),
            _ => None,
        }
    }
}

impl Drop for Hook {
    fn drop(&mut self) {
        karo_text::env::unset(CHILD_ENV);
        karo_text::env::unset(PROC_ENV);
    }
}
