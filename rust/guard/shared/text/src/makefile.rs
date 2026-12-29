// The project's Makefile, read whole. Its targets stand in pieces, `scripts/make/<subject>.mk`, which the root file includes by one form of
// line (S1813), so a reader that opened the root file alone would miss each target and say nothing. What reads the targets, or asks
// whether the Makefile changed, asks here.

use std::io;
use std::path::Path;

pub const ROOT: &str = "Makefile";
// The folder of the pieces, from the tree's top.
pub const PIECES: &str = "scripts/make/";
// How a line includes a piece, up to the piece's name: one of the tools' own, or one of the project's, which `project.mk` names (S2834).
const INCLUDES: [&str; 2] = ["include $(MAKE_PARTS)", "include $(PROJECT_PARTS)"];
// How the Makefile of a project with no tools of its own includes the tools' Makefile, wherever that stands. Of the pieces that one includes, the
// project's tree holds `project.mk` and those it names.
const TOOLS: &str = "include $(TOOLS_AT)/Makefile";
const PROJECT: &str = "project.mk";

// The piece a line includes, as a path from the tree's top.
fn included(line: &str) -> Option<String> {
    let name = if line.trim_end() == TOOLS {
        PROJECT
    } else {
        INCLUDES.iter().find_map(|i| line.strip_prefix(i))?
    };
    Some(format!("{PIECES}{}", name.trim_end()))
}

// Whether `path`, from the tree's top, is the root file or a piece.
#[must_use]
pub fn holds(path: &str) -> bool {
    path == ROOT || piece(path)
}

// Whether `path`, from the tree's top, is a piece.
#[must_use]
pub fn piece(path: &str) -> bool {
    path.strip_prefix(PIECES)
        .is_some_and(|name| name.ends_with(".mk") && !name.contains('/'))
}

// The top of the tree that the file at `path`, an absolute path, is the Makefile of or a piece of, by its name alone; none for another file.
#[must_use]
pub fn top_of(path: &str) -> Option<&str> {
    let top = match path.rsplit_once('/')? {
        (top, ROOT) => top,
        (folder, _) => {
            let top = folder.strip_suffix(PIECES.trim_end_matches('/'))?;
            let top = top.strip_suffix('/')?;
            piece(&path[top.len() + 1..]).then_some(top)?
        }
    };
    Some(if top.is_empty() { "/" } else { top })
}

// The Makefile as make reads it, each include line replaced by its piece, `read` giving a file by its path from the tree's top. A root
// file from before the split has no such line and is given as it stands.
//
// # Errors
//
// What `read` answers for the root file or a piece it names.
pub fn text_by<E>(mut read: impl FnMut(&str) -> Result<String, E>) -> Result<String, E> {
    let mut out = String::new();
    put(&mut read, ROOT, &mut out)?;
    Ok(out)
}

// The file at `path` put onto `out`, each include line replaced by its piece.
fn put<E>(
    read: &mut impl FnMut(&str) -> Result<String, E>,
    path: &str,
    out: &mut String,
) -> Result<(), E> {
    for line in read(path)?.split_inclusive('\n') {
        match included(line) {
            Some(piece) => {
                put(read, &piece, out)?;
                if !out.ends_with('\n') {
                    out.push('\n');
                }
            }
            None => out.push_str(line),
        }
    }
    Ok(())
}

// The Makefile of the tree at `root`, whole.
//
// # Errors
//
// The root file or a piece it names cannot be read; the error names the file.
pub fn text(root: &Path) -> io::Result<String> {
    text_by(|path| {
        let at = root.join(path);
        std::fs::read_to_string(&at)
            .map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", at.display())))
    })
}

// The root file and each piece it includes, by their paths from the top of the tree at `root`; the root file alone where it cannot be
// read.
#[must_use]
pub fn files(root: &Path) -> Vec<String> {
    let mut out = vec![ROOT.to_owned()];
    let mut at = 0;
    while at < out.len() {
        let text = std::fs::read_to_string(root.join(&out[at])).unwrap_or_default();
        out.extend(text.lines().filter_map(included));
        at += 1;
    }
    out
}

// Copies the Makefile of the tree at `from`, its pieces with it, into the tree at `to`: a test that runs a real recipe in a scratch tree.
//
// # Panics
//
// A file cannot be read or written.
pub fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to.join(PIECES)).unwrap();
    for path in files(from) {
        std::fs::copy(from.join(&path), to.join(&path)).unwrap();
    }
}

#[cfg(test)]
mod tests;
