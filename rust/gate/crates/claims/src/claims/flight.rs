// Marks a claims check as in flight, so that others can see it rather than guess: `make claims-bundle` and `make claims-triage` mark
// their bundle, `make claims-checked` and `make claims-triaged` clear it, and `make land` waits for a claims round only while a live
// mark stands.

use std::path::{Component, Path, PathBuf};

use karo_base::sha256;
use karo_text::pyjson::py_float;
use serde_json::Value;

use crate::record::repo::{fail, Fail};

// A mark older than this is stale. It is as long as a landing waits for the claims, so no landing would still be waiting on it.
// PROCESS: CLAIMS_REFUSAL_ROUTED_EARLY.in_flight_waits
pub const MAX_AGE_S: f64 = 1200.0;

// `p` made absolute, with every symlink resolved in the part of it that exists and the rest appended.
pub fn resolved(p: &Path) -> PathBuf {
    let mut clean = PathBuf::new();
    for c in std::path::absolute(p).unwrap_or_default().components() {
        if c == Component::ParentDir {
            clean.pop();
        } else {
            clean.push(c);
        }
    }
    let found = clean.ancestors().find_map(|anc| {
        let real = std::fs::canonicalize(anc).ok()?;
        let rest = clean.strip_prefix(anc).unwrap_or(anc);
        Some(if rest.as_os_str().is_empty() {
            real
        } else {
            real.join(rest)
        })
    });
    found.unwrap_or(clean)
}

// Where the marks are kept: `claims-in-flight/` in the git common directory of `root`'s tree, so that a worktree, whose `.git` is a
// file, and the landing's tree beside it meet in one place. Outside any repository, `root/.git`.
fn dir(root: &Path) -> PathBuf {
    karo_text::layout::common_dir(root)
        .unwrap_or_else(|| root.join(".git"))
        .join("claims-in-flight")
}

fn name(bundle: &Path) -> String {
    format!(
        "{}.json",
        &sha256::hex(resolved(bundle).to_string_lossy().as_bytes())[..16]
    )
}

// The time now, in seconds since the Unix epoch.
pub fn now() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

// Marks `bundle` as in flight: built, its check about to be dispatched.
pub fn mark(root: &Path, bundle: &Path) -> Result<(), Fail> {
    let d = dir(root);
    std::fs::create_dir_all(&d).map_err(fail)?;
    let text = format!(
        "{{\"bundle\": {}, \"at\": {}}}",
        karo_text::pyjson::ascii_string(&resolved(bundle).to_string_lossy(), true),
        py_float(now())
    );
    std::fs::write(d.join(name(bundle)), text).map_err(fail)
}

// Clears the mark of `bundle`, whose reply is recorded.
pub fn clear(root: &Path, bundle: &Path) {
    let _ = std::fs::remove_file(dir(root).join(name(bundle)));
}

// A JSON value as a number, 0 where it is absent; an error where it does not read as one.
fn float(v: Option<&Value>) -> Result<f64, Fail> {
    match v {
        None => Ok(0.0),
        Some(Value::Number(n)) => Ok(n.as_f64().unwrap_or(0.0)),
        Some(Value::Bool(b)) => Ok(f64::from(u8::from(*b))),
        Some(Value::String(s)) => karo_text::py_text::strip(s)
            .parse()
            .map_err(|_| format!("ValueError: could not convert string to float: {s:?}")),
        Some(other) => Err(format!(
            "TypeError: float() argument must be a string or a real number, not {other}"
        )),
    }
}

// The bundles in flight at `now`: marked within [`MAX_AGE_S`] and not cleared.
pub fn live(root: &Path, now: f64) -> Result<Vec<String>, Fail> {
    let d = dir(root);
    let mut files: Vec<PathBuf> = std::fs::read_dir(&d)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    files.sort();
    let mut out = Vec::new();
    for f in files {
        let Ok(rec) = std::fs::read_to_string(&f).map(|t| serde_json::from_str::<Value>(&t)) else {
            continue;
        };
        let Ok(rec) = rec else { continue };
        let at = float(rec.as_object().ok_or("AttributeError: 'get'")?.get("at"))?;
        if now - at <= MAX_AGE_S {
            let fallback = f
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            out.push(
                rec.get("bundle")
                    .map_or(fallback, crate::record::bundle::py_str),
            );
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
