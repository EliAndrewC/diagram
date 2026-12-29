// The project's file that a filing rolls over, the money tooltips' `backfill.md`: the verbs `roll-over` and `roll-over-alone`, given paths
// from the tree's top, a line each. Which file it is, the filing knows by `rolling-files` of `.settings/project/names.toml`.

use std::path::Path;
use std::process::Command;

use karo_gate_core::{spawn, spec_dir};
use karo_maps_record::backfill_parts::{self, DIR, FEATURE, FILE, SERIES};

// Whether `path` is the backfill or, where `parts` are asked too, one of its parts.
fn is_ours(path: &str, parts: bool) -> bool {
    let under = |file: &str| file.strip_prefix(DIR).is_some_and(|r| r.starts_with('/'));
    spec_dir::feature_of(path)
        .is_some_and(|(feature, file)| feature == FEATURE && (file == FILE || parts && under(file)))
}

// The backfill among `paths` rolled over where it stands past the md-size bar: each part written, a line each; nothing where it is within.
pub fn over(root: &Path, paths: &str) -> Result<String, String> {
    if !paths.lines().any(|p| is_ours(p, false)) {
        return Ok(String::new());
    }
    let parts = backfill_parts::write(&spec_dir::dir(root, FEATURE))?;
    let home = spec_dir::rel(root, FEATURE);
    let parts = parts.iter().map(|part| format!("{home}/{part}"));
    Ok(parts.collect::<Vec<_>>().join("\n"))
}

// Those of `paths` that a roll-over alone changed: the backfill or a part of it, where the file the index holds, read whole with its
// parts, is `HEAD`'s.
pub fn alone(root: &Path, paths: &str) -> String {
    let ours: Vec<&str> = paths.lines().filter(|p| is_ours(p, true)).collect();
    let home = spec_dir::rel(root, FEATURE);
    let whole = |rev: &str| {
        SERIES.full_with(&|rel: &str| {
            let at = format!("{rev}:{home}/{rel}");
            // byte for byte: a part cut short of its last newline reads as another text
            let mut show = Command::new("git");
            let said = spawn::output(show.current_dir(root).args(["show", &at])).ok()?;
            let text = String::from_utf8_lossy(&said.stdout).into_owned();
            said.status.success().then_some(text)
        })
    };
    if ours.is_empty() || whole("") != whole("HEAD") {
        return String::new();
    }
    ours.join("\n")
}

#[cfg(test)]
mod tests;
