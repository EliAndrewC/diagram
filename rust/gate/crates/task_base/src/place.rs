// The repository root and a feature's directory, as the tick, the filings, the lane and the landing find them, and the two types that the
// task gate's commands share.

use std::path::{Path, PathBuf};

use l7r_base::py_text::strip;

// A step's answer, or what it raised.
pub type Raise<T> = Result<T, String>;

// What an ask reads of its environment: the process's, or a test's own.
pub type Env<'e> = &'e dyn Fn(&str) -> Option<String>;

// The repository root: git's answer, or the nearest ancestor holding `specs/`, or `start` itself.
#[must_use]
pub fn repo_root(start: &Path) -> PathBuf {
    let out = l7r_gate_core::spawn::output(
        crate::git_command()
            .args(["rev-parse", "--show-toplevel"])
            .current_dir(start),
    );
    match out {
        Ok(o) if o.status.success() => PathBuf::from(strip(&String::from_utf8_lossy(&o.stdout))),
        _ => {
            let here = start.canonicalize().unwrap_or(start.to_path_buf());
            here.ancestors()
                .find(|c| c.join("specs").is_dir())
                .map_or(here.clone(), Path::to_path_buf)
        }
    }
}

// The directory of a feature: the one named `feature`, or the only one it names by number, in either layout of `specs/`; None where there
// is none, or several. An empty name gives `specs/` itself, for a lane batch that names no feature.
#[must_use]
pub fn spec_dir(root: &Path, feature: &str) -> Option<PathBuf> {
    if feature.is_empty() {
        let specs = root.join("specs");
        return specs.is_dir().then_some(specs);
    }
    let name = feature.strip_prefix("./").unwrap_or(feature);
    l7r_records::features::lookup::dir_named(root, name)
        .or_else(|| crate::feature_at(root, name).ok())
}

// A feature as the registry keys it: its number (`451` of `451`, `451-slug` or `specs/451-slug/`), else the word given.
#[must_use]
pub fn feature_key(f: &str) -> String {
    let name = f
        .trim()
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("");
    let digits: String = name.chars().take_while(char::is_ascii_digit).collect();
    if digits.is_empty() {
        name.to_owned()
    } else {
        digits
    }
}
