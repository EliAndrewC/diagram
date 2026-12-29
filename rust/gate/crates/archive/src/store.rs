// The host's one working copy of the archive repository: its lock, its git, and the writing of captures and copies. The `semantic` crate
// commits its index here too, through [`Archive::git`] and under the same lock.
//
// Every tree on the host shares the one copy, `source-archive/` in the tooling home of the main checkout (`karo_os::tooling_home`), so
// that no tree needs a clone of its own. It is written and pushed under the lock `source-archive.lock` beside it, and pushed straight to
// GitHub. The access token reaches git as `GIT_CONFIG_*` environment entries, so that it never stands on a command line, in a file or
// in a log.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::{Error, Result};

pub const WORKDIR: &str = "source-archive";
pub const LOCK: &str = "source-archive.lock";
pub const UNPUSHED: &str = "source-archive.unpushed";
// The buffer git may fill before it sends a push over HTTP, in bytes. 512 MiB is more than one backfill batch
// ([`crate::backfill::PUSH_EVERY`], 200 MiB) with its last capture, and more than the largest single capture met (175 MB), so that a
// pack goes in one request.
// PROCESS: GUESS - a size chosen above both; no process decision sets it.
pub const POST_BUFFER: u64 = 512 << 20;

// The environment that authenticates git to GitHub with the access token, as an extra header. [`Archive::git`] sets it in place of every
// `GIT_CONFIG_*` entry of the process's own.
// PROCESS: SECRET_NEVER_COMMITTED.token_through_environment
#[must_use]
pub fn git_env(token: &str) -> Vec<(String, String)> {
    let basic = b64(format!("x-access-token:{token}").as_bytes());
    vec![
        ("GIT_CONFIG_COUNT".into(), "1".into()),
        (
            "GIT_CONFIG_KEY_0".into(),
            "http.https://github.com/.extraheader".into(),
        ),
        (
            "GIT_CONFIG_VALUE_0".into(),
            format!("AUTHORIZATION: basic {basic}"),
        ),
        ("GIT_TERMINAL_PROMPT".into(), "0".into()),
    ]
}

// The token for the clone and the push, from the gate's `github-token` run in the main checkout. Empty where there is none: git then
// fails and says so itself.
#[cfg(not(test))]
#[must_use]
pub fn token(root: &Path) -> String {
    token_from(
        &karo_os::kept_build::launcher(&karo_gate_core::record::repo::tree_of(root)),
        &karo_gate_core::record::repo::mirror_of(root),
    )
}

// [`token`] from the launcher `gate`, run in the main checkout `mirror`.
#[must_use]
pub fn token_from(gate: &Path, mirror: &Path) -> String {
    Command::new(gate)
        .arg("github-token")
        .current_dir(mirror)
        .output()
        .map_or_else(
            |_| String::new(),
            |o| karo_text::py_text::strip(&String::from_utf8_lossy(&o.stdout)).to_owned(),
        )
}

// The working copy and how git reaches its remote.
#[derive(Debug, Clone)]
pub struct Archive {
    pub home: PathBuf,
    pub dir: PathBuf,
    pub remote: String,
    // `None` leaves git the process's own environment; otherwise these entries are set over it.
    pub env: Option<Vec<(String, String)>>,
    // The GM's downloads, which [`crate::manifest::place_gm`] copies from ([`crate::manifest::gm_dir`]).
    pub gm: PathBuf,
    // The git to run: a field so that a test can name one that fails.
    pub git_program: String,
}

#[must_use]
pub fn remote() -> String {
    format!("{}.git", l7r_gate_research::record::archive::REPO)
}

fn os_error(e: &std::io::Error, what: &Path) -> Error {
    Error::new("OSError", format!("{e}: '{}'", what.display()))
}

impl Archive {
    #[must_use]
    pub fn new(home: &Path, env: Option<Vec<(String, String)>>) -> Self {
        Self {
            home: home.to_path_buf(),
            dir: home.join(WORKDIR),
            remote: remote(),
            env,
            gm: crate::manifest::gm_dir(),
            git_program: "git".to_owned(),
        }
    }

    // The lock, held while the returned file is open (`flock`, waited for a second at a time): a `TimeoutError` past `timeout` seconds.
    //
    // # Errors
    // The lock file cannot be made, or the lock is not had in time.
    pub fn locked(&self, timeout: f64) -> Result<std::fs::File> {
        let at = self.home.join(LOCK);
        match karo_os::tool::flock_within(&at, timeout) {
            Ok(Some(f)) => Ok(f),
            Ok(None) => Err(Error::new(
                "TimeoutError",
                format!("could not take {} within {}s", at.display(), py_g(timeout)),
            )),
            Err(e) => Err(os_error(&e, &at)),
        }
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(&self.git_program);
        cmd.args(args);
        if let Some(env) = &self.env {
            for (k, _) in std::env::vars().filter(|(k, _)| k.starts_with("GIT_CONFIG_")) {
                cmd.env_remove(k);
            }
            cmd.envs(env.iter().map(|(k, v)| (k, v)));
        }
        cmd
    }

    // The output of `git -C <dir> <args>`. With `check`, a non-zero exit is a `CalledProcessError`.
    //
    // # Errors
    // git cannot start, or (with `check`) exits non-zero.
    pub fn git(&self, args: &[&str], check: bool) -> Result<Output> {
        let dir = self.dir.to_string_lossy().into_owned();
        let mut all = vec!["-C", dir.as_str()];
        all.extend_from_slice(args);
        let out = karo_os::spawn::output(&mut self.command(&all))
            .map_err(|e| os_error(&e, Path::new("git")))?;
        if check && !out.status.success() {
            return Err(Error::new(
                "CalledProcessError",
                format!(
                    "Command '{}' returned non-zero exit status {}.",
                    py_list(
                        &["git"]
                            .into_iter()
                            .chain(all.iter().copied())
                            .collect::<Vec<_>>()
                    ),
                    out.status.code().unwrap_or(-1)
                ),
            ));
        }
        Ok(out)
    }

    // Clones the repository where there is no working copy yet. A clone of an empty repository is put on `main`.
    //
    // # Errors
    // The clone fails (`RuntimeError`), or a git step after it.
    pub fn ensure(&self) -> Result<()> {
        if self.dir.join(".git").is_dir() {
            return Ok(());
        }
        let up = self.dir.parent().unwrap_or(&self.dir);
        std::fs::create_dir_all(up).map_err(|e| os_error(&e, up))?;
        let dir = self.dir.to_string_lossy().into_owned();
        let mut clone = self.command(&["clone", "-q", &self.remote, &dir]);
        let done =
            karo_os::spawn::output(&mut clone).map_err(|e| os_error(&e, Path::new("git")))?;
        if !done.status.success() {
            let said = String::from_utf8_lossy(&done.stderr);
            return Err(Error::new(
                "RuntimeError",
                format!(
                    "could not clone the archive: {}",
                    first_chars(karo_text::py_text::strip(&said), 300)
                ),
            ));
        }
        if !self
            .git(&["rev-parse", "--verify", "-q", "HEAD"], false)?
            .status
            .success()
        {
            self.git(&["checkout", "-q", "-b", "main"], true)?;
        }
        self.git(&["config", "user.name", "diagram source archive"], true)?;
        self.git(&["config", "user.email", "noreply@anthropic.com"], true)?;
        Ok(())
    }

    // The bytes committed and not yet pushed, as the counter file says; 0 where it is missing or holds no number.
    #[must_use]
    pub fn unpushed(&self) -> u64 {
        std::fs::read_to_string(self.home.join(UNPUSHED))
            .ok()
            .and_then(|t| karo_text::py_text::strip(&t).parse().ok())
            .unwrap_or(0)
    }

    fn count(&self, n: u64) -> Result<()> {
        let at = self.home.join(UNPUSHED);
        std::fs::write(&at, n.to_string()).map_err(|e| os_error(&e, &at))
    }

    // Writes `files` under `rel` and commits them; call it under the lock. Returns the directory used: `rel`, or `rel-2`, `rel-3` and so on
    // where a capture of the same second stands there already, since a capture is never written over an earlier one.
    //
    // # Errors
    // A write or a git step.
    pub fn put(&self, rel: &str, files: &[(String, Vec<u8>)], message: &str) -> Result<String> {
        let mut used = rel.to_owned();
        let mut n = 1;
        while self.dir.join(&used).exists() {
            n += 1;
            used = format!("{rel}-{n}");
        }
        let d = self.dir.join(&used);
        std::fs::create_dir_all(&d).map_err(|e| os_error(&e, &d))?;
        for (name, body) in files {
            std::fs::write(d.join(name), body).map_err(|e| os_error(&e, &d.join(name)))?;
        }
        self.git(&["add", "--", &used], true)?;
        self.git(&["commit", "-q", "-m", message], true)?;
        let total: usize = files.iter().map(|(_, b)| b.len()).sum();
        self.count(self.unpushed() + u64::try_from(total).unwrap_or(u64::MAX))?;
        Ok(used)
    }

    // Copies the GM's file or folder to `rel` and commits it; call it under the lock. False where something is there already.
    //
    // # Errors
    // A copy or a git step.
    pub fn copy_in(&self, rel: &str, source: &Path) -> Result<bool> {
        let dest = self.dir.join(rel);
        if dest.exists() {
            return Ok(false);
        }
        let up = dest.parent().unwrap_or(&dest);
        std::fs::create_dir_all(up).map_err(|e| os_error(&e, up))?;
        let bytes = copy_tree(source, &dest)?;
        self.git(&["add", "--", rel], true)?;
        self.git(
            &[
                "commit",
                "-q",
                "-m",
                &format!("the GM's downloaded copy: {rel}"),
            ],
            true,
        )?;
        self.count(self.unpushed() + bytes)?;
        Ok(true)
    }

    // Writes one file at `rel` and commits it, unless something is there already; call it under the lock.
    //
    // # Errors
    // A write or a git step.
    pub fn put_file(&self, rel: &str, body: &[u8], message: &str) -> Result<()> {
        let at = self.dir.join(rel);
        if at.exists() {
            return Ok(());
        }
        let up = at.parent().unwrap_or(&at);
        std::fs::create_dir_all(up).map_err(|e| os_error(&e, up))?;
        std::fs::write(&at, body).map_err(|e| os_error(&e, &at))?;
        self.git(&["add", "--", rel], true)?;
        self.git(&["commit", "-q", "-m", message], true)?;
        self.count(self.unpushed() + u64::try_from(body.len()).unwrap_or(u64::MAX))
    }

    // Pushes `main`; call it under the lock. Empty on success or where nothing is committed yet, else git's complaint.
    //
    // # Errors
    // git cannot start, or the counter cannot be written.
    pub fn push(&self) -> Result<String> {
        if !self
            .git(&["rev-parse", "--verify", "-q", "HEAD"], false)?
            .status
            .success()
        {
            return Ok(String::new());
        }
        // git sends a pack larger than its buffer (1 MB by default) in chunks, and GitHub refused a pack of 175 MB sent so, with HTTP 408
        let buffer = format!("http.postBuffer={POST_BUFFER}");
        let done = self.git(&["-c", &buffer, "push", "-q", "origin", "HEAD:main"], false)?;
        if !done.status.success() {
            let said = String::from_utf8_lossy(&done.stderr);
            let said = first_chars(karo_text::py_text::strip(&said), 300);
            return Ok(if said.is_empty() {
                format!("git push exited {}", done.status.code().unwrap_or(-1))
            } else {
                said
            });
        }
        self.count(0)?;
        Ok(String::new())
    }
}

// Copies a file, or a folder with all it holds, to `dest`. Returns the bytes copied.
fn copy_tree(source: &Path, dest: &Path) -> Result<u64> {
    if source.is_dir() {
        std::fs::create_dir_all(dest).map_err(|e| os_error(&e, dest))?;
        let mut total = 0;
        let mut entries: Vec<PathBuf> = std::fs::read_dir(source)
            .map_err(|e| os_error(&e, source))?
            .flatten()
            .map(|e| e.path())
            .collect();
        entries.sort();
        for p in entries {
            let name = p.file_name().map(PathBuf::from).unwrap_or_default();
            total += copy_tree(&p, &dest.join(name))?;
        }
        return Ok(total);
    }
    // the file's times are not kept, since git keeps none
    std::fs::copy(source, dest).map_err(|e| os_error(&e, source))
}

// Standard base64, padded.
#[must_use]
pub fn b64(data: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(ALPHABET[((n >> (18 - 6 * i)) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[must_use]
pub fn first_chars(text: &str, n: usize) -> String {
    text.chars().take(n).collect()
}

// A timeout as the message prints it, with no `.0` after a whole number.
fn py_g(x: f64) -> String {
    karo_text::pyjson::py_float(x)
        .trim_end_matches(".0")
        .to_owned()
}

// A list of strings in Python's notation, for the text of a `CalledProcessError`.
fn py_list(items: &[&str]) -> String {
    let inner: Vec<String> = items
        .iter()
        .map(|s| karo_text::pyjson::value_repr(&serde_json::json!(s)))
        .collect();
    format!("[{}]", inner.join(", "))
}

#[cfg(test)]
mod tests;
