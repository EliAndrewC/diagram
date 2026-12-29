// What a manifest or cargo's configuration says to cargo: its text without comments, blank lines and the white space about a line. A
// comment in one names no input of any build, so keyed by its whole text the workspace's manifest voided every crate's kept result.
//
// WHAT CARGO DOES OF IT, tried on cargo 1.87.0 (2026-12-25, a workspace of two crates, one built from the other): a comment written
// into the workspace's manifest, a crate's own or `.cargo/config.toml` leaves every unit of a test build fresh, its time moved or not.
// Clippy's units are fresh too but for the workspace's manifest: clippy-driver names the `Cargo.toml` of its working directory among
// the files it read, so cargo checks every crate again when that file's time moves ([`timed`]).
//
// A tool build is told short by the same rule, written again in shell (`_build_slot_said`, `scripts/hooks/lib/build-slot.sh`): change both.

use karo_base::sha256;

const MANIFEST: &str = "rust/Cargo.toml";
const CONFIG: &str = ".cargo/config.toml";

// Is `path` a file read by what it says: a manifest, or cargo's configuration?
pub(super) fn read_so(path: &str) -> bool {
    path == CONFIG || path.rsplit('/').next() == Some("Cargo.toml")
}

// Does a build of `cmd` compile again when the time of `path`, a file read by what it says, moves? Only a lint does, and only for the
// workspace's manifest.
pub(super) fn timed(cmd: &str, path: &str) -> bool {
    path == MANIFEST && cmd.starts_with("lint")
}

// The id of what `text` says; none where a line of it is no form [`bare`] reads, and its whole text is its id then.
pub(super) fn id(text: &str) -> Option<String> {
    let mut said = String::new();
    for line in text.lines() {
        let (line, _) = bare(line)?;
        if !line.is_empty() {
            said.push_str(line);
            said.push('\n');
        }
    }
    Some(sha256::hex(said.as_bytes()))
}

// `line` without its comment and the white space about it, and how many brackets it leaves open; none where a string is left open or
// is a multi-line one.
pub(in super::super) fn bare(line: &str) -> Option<(&str, i32)> {
    let (mut quote, mut depth, mut end) = (None, 0, line.len());
    for (at, c) in line.char_indices() {
        match (quote, c) {
            (Some(q), _) if q == c => quote = None,
            (Some('"'), '\\') => return None,
            (None, '"' | '\'') => quote = Some(c),
            (None, '#') => {
                end = at;
                break;
            }
            (None, '[' | '{') => depth += 1,
            (None, ']' | '}') => depth -= 1,
            _ => {}
        }
    }
    let multi = line.contains("\"\"\"") || line.contains("'''");
    (quote.is_none() && !multi).then(|| (line[..end].trim(), depth))
}
