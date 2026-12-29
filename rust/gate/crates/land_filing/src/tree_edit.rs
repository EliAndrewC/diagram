// A tree made from another by one writing of a scratch index. The index holds every file of the repository (42,000), so each git command
// that changes it reads and writes some 5 MB: a filing that moved five features by a command for each directory taken out and each put
// in wrote it eleven times for one tree (0.5 to 1 s each on a busy machine, 2026-12-25). Here every path goes in by one command.

use std::path::Path;
use std::process::Command;

// What is done to a tree's paths, in order, as `git update-index --index-info` reads it.
#[derive(Default)]
pub struct Edits(String);

impl Edits {
    // The file `path` taken out, whether or not the tree has it.
    pub fn out(&mut self, path: &str) {
        self.0 += &format!("0 {}\t{path}\0", "0".repeat(40));
    }

    // The file `id` put in at `path`, over what stands there.
    pub fn put(&mut self, mode: &str, id: &str, path: &str) {
        self.0 += &format!("{mode} {id}\t{path}\0");
    }

    // Every file `rev` has at or under one of `paths` taken out.
    //
    // # Errors
    //
    // Where git cannot read `rev`.
    pub fn out_of(&mut self, tree: &Path, rev: &str, paths: &[&str]) -> Result<(), String> {
        for (_, _, path) in held(tree, rev, paths)? {
            self.out(&path);
        }
        Ok(())
    }

    // Every file `rev` has at or under one of `paths` put in as `rev` has it; their paths, none for a path `rev` does not have.
    //
    // # Errors
    //
    // Where git cannot read `rev`.
    pub fn put_from(
        &mut self,
        tree: &Path,
        rev: &str,
        paths: &[&str],
    ) -> Result<Vec<String>, String> {
        let rows = held(tree, rev, paths)?;
        let put = rows.into_iter().map(|(mode, id, path)| {
            self.put(&mode, &id, &path);
            path
        });
        Ok(put.collect())
    }

    // Each `(mode, path, text)` of `files` put in, its text written to the store: a git for each, since a filing writes a
    // few and the index is not touched.
    //
    // # Errors
    //
    // Where a text cannot be written, or git fails.
    pub fn put_texts(
        &mut self,
        tree: &Path,
        files: &[(String, String, String)],
    ) -> Result<(), String> {
        let dir = karo_os::tempdir::TempDir::new("karo-tree-edit");
        let at = dir.path().join("text");
        for (mode, path, text) in files {
            std::fs::write(&at, text).map_err(crate::io)?;
            let args = ["hash-object", "-w", "--", &at.to_string_lossy()];
            let id = asked(tree, None, &args, "")?;
            self.put(mode, id.trim(), path);
        }
        Ok(())
    }

    // The tree `of` with these edits made, its id.
    //
    // # Errors
    //
    // Where git fails.
    pub fn made(&self, tree: &Path, of: &str) -> Result<String, String> {
        let dir = karo_os::tempdir::TempDir::new("karo-tree-edit");
        let index = dir.path().join("index");
        let index = Some(index.as_path());
        asked(tree, index, &["read-tree", of], "")?;
        if !self.0.is_empty() {
            asked(
                tree,
                index,
                &["update-index", "-z", "--index-info"],
                &self.0,
            )?;
        }
        Ok(asked(tree, index, &["write-tree"], "")?.trim().to_owned())
    }
}

// The mode, the id and the path of each file `rev` has at or under one of `paths`.
fn held(tree: &Path, rev: &str, paths: &[&str]) -> Result<Vec<(String, String, String)>, String> {
    if paths.is_empty() {
        return Ok(Vec::new()); // git would list the whole tree
    }
    let mut args = vec!["ls-tree", "-z", "--full-tree", "-r", rev, "--"];
    args.extend(paths);
    let said = asked(tree, None, &args, "")?;
    // `<mode> blob <id>\t<path>`
    let row = |r: &str| {
        let (what, path) = r.split_once('\t')?;
        let (mode, rest) = what.split_once(' ')?;
        let (_, id) = rest.split_once(' ')?;
        Some((mode.to_owned(), id.to_owned(), path.to_owned()))
    };
    Ok(said.split('\0').filter_map(row).collect())
}

// What `git <args>` printed in `tree`, `input` on its stdin, by the scratch index `index` where one is given.
pub(super) fn asked(
    tree: &Path,
    index: Option<&Path>,
    args: &[&str],
    input: &str,
) -> Result<String, String> {
    let mut git = Command::new("git");
    git.arg("-C").arg(tree).args(args);
    if let Some(index) = index {
        git.env("GIT_INDEX_FILE", index);
    }
    let done = karo_os::spawn::fed_bytes(&mut git, input.as_bytes().to_vec())
        .map_err(|e| format!("git {}: {e}", args.join(" ")))?;
    if done.status.success() {
        return Ok(String::from_utf8_lossy(&done.stdout).into_owned());
    }
    let why = String::from_utf8_lossy(&done.stderr).trim().to_owned();
    Err(format!("git {} failed: {why}", args.join(" ")))
}

#[cfg(test)]
mod tests;
