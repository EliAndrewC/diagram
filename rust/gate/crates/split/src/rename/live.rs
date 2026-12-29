// The folders and files that no commit holds: what stands at the top of a `.git` or of `~/.cache` under the factory's names, and the git
// refs below the tooling's own part. It says what it would do, and does it only when told to. Everything that writes there must have stopped.

use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::record::repo::git;

use super::names::{Names, Whose};

// # Errors
// The folder cannot be read, a new name is taken already, or a rename fails.
pub fn folder(at: &Path, names: &Names, write: bool) -> Result<String, String> {
    let said = |e: std::io::Error| format!("{}: {e}", at.display());
    let mut moves = Vec::new();
    for entry in std::fs::read_dir(at).map_err(said)? {
        let old = entry
            .map_err(said)?
            .file_name()
            .to_string_lossy()
            .into_owned();
        let (new, n) = names.renamed(&old, Whose::Factory);
        if n > 0 {
            if at.join(&new).symlink_metadata().is_ok() {
                return Err(format!("{old} would be {new}, which stands already"));
            }
            moves.push((old, new));
        }
    }
    moves.sort();
    let is_git = at.join("HEAD").is_file();
    let refs = if is_git {
        git(
            at,
            &[
                "for-each-ref",
                "--format=%(objectname) %(refname)",
                &names.refs(),
            ],
        )
    } else {
        String::new()
    };
    let refs: Vec<(&str, &str)> = refs.lines().filter_map(|l| l.split_once(' ')).collect();
    let mut out = String::new();
    for (old, new) in &moves {
        let _ = writeln!(out, "{old} -> {new}");
        if write {
            std::fs::rename(at.join(old), at.join(new)).map_err(said)?;
        }
    }
    for (id, old) in &refs {
        // a bare name between two `/` is a name of its own
        let new = names.renamed(old, Whose::Factory).0;
        let _ = writeln!(out, "{old} -> {new}");
        if write {
            git(at, &["update-ref", &new, id]);
            if git(at, &["rev-parse", "--verify", "-q", &new]).trim() != *id {
                return Err(format!("{new} could not be written; {old} stands"));
            }
            git(at, &["update-ref", "-d", old, id]);
        }
    }
    let done = if write {
        "renamed"
    } else {
        "to be renamed; WRITE=1 does it"
    };
    let _ = writeln!(
        out,
        "{} files and folders and {} refs {done}",
        moves.len(),
        refs.len()
    );
    Ok(out)
}
