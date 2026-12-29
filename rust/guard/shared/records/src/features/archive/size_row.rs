// THE SIZE BASELINE'S ROW OF A FILE THE ARCHIVE REMOVES OR THAT MOVES WITH ITS FEATURE: a roll-over or fold that removes a file takes its row out of the md-size
// baseline with it, because `karo-gate check md-size` refuses a row that names no file in every change that touches a .md, so one
// row left behind would refuse every filing until it was taken out by hand. A row names a feature's file by its number (`F498/plan.md`), so
// it stands wherever the feature does; one that names it by its path is taken along when the directory moves ([`moved`]).

use std::path::Path;

use serde_json::Value;

use super::super::spec_dir;
use super::io;

// One row `{"file","bytes"}` for each .md file that may stand over the size bar, at the size it had when the check was armed.
pub const BASELINE: &str = "rust/gate/crates/checks/md-size-baseline.jsonl";

// Is `line`, a row of the baseline, the row of a file `of` answers for?
#[must_use]
pub fn names(line: &str, of: &dyn Fn(&str) -> bool) -> bool {
    serde_json::from_str::<Value>(line).is_ok_and(|row| row["file"].as_str().is_some_and(of))
}

// `path` removed, and its row taken out of its own tree's baseline, which is then staged as the archive's other writes are; a tree
// with no baseline, and a file with no row, leave it as it stands.
//
// # Errors
// A file that cannot be removed, or a baseline that cannot be written or staged.
pub(super) fn remove(path: &Path) -> Result<(), String> {
    io(path, std::fs::remove_file(path))?;
    // the tree the file is in, never one above it: a pool tree stands inside the main checkout
    let Some(root) = path.ancestors().skip(1).find(|d| d.join(".git").exists()) else {
        return Ok(());
    };
    let at = karo_text::settings_dir::at(root, BASELINE);
    let Ok(text) = std::fs::read_to_string(&at) else {
        return Ok(());
    };
    let rel = path.strip_prefix(root).unwrap_or(path).to_string_lossy();
    let left: String = text
        .split_inclusive('\n')
        .filter(|line| !names(line, &|file| spec_dir::names(file, &rel)))
        .collect();
    written(root, &text, &left)
}

// The row of the file `from`, or the rows of the files under the directory `from`, given their paths under `to`, both from `root`, whose baseline is then staged.
//
// # Errors
// A baseline that cannot be written or staged.
pub fn moved(root: &Path, from: &str, to: &str) -> Result<(), String> {
    let text =
        std::fs::read_to_string(karo_text::settings_dir::at(root, BASELINE)).unwrap_or_default();
    let under = format!("{from}/");
    let now: String = text
        .split_inclusive('\n')
        .map(|line| {
            if names(line, &|file| file == from || file.starts_with(&under)) {
                line.replacen(from, to, 1)
            } else {
                line.to_owned()
            }
        })
        .collect();
    written(root, &text, &now)
}

// `now` written over the baseline of the tree at `root` and staged, where it differs from `text`, what the file holds.
fn written(root: &Path, text: &str, now: &str) -> Result<(), String> {
    if now == text {
        return Ok(());
    }
    let at = karo_text::settings_dir::at(root, BASELINE);
    io(&at, std::fs::write(&at, now))?;
    let tracked = karo_text::settings_dir::tracked(root, BASELINE);
    super::stage_paths(root, &[&tracked])
}

#[cfg(test)]
mod tests {
    use karo_os::tempdir::TempDir;

    use super::{remove, BASELINE};

    // The removed file's row goes and every other line stays byte for byte, a line that is no row too; a file with no row, a tree
    // with no baseline and a file in no repository change nothing but the file.
    #[test]
    fn a_removed_file_s_row_goes_with_it_and_no_other_line_does() {
        let dir = TempDir::new("size-row");
        let root = dir.path().join("tree");
        let spec = root.join("specs/open/features/476-x");
        std::fs::create_dir_all(&spec).unwrap();
        std::fs::create_dir_all(root.join(BASELINE).parent().unwrap()).unwrap();
        let file = |name: &str| {
            let at = spec.join(name);
            std::fs::write(&at, "x\n").unwrap();
            at
        };
        let rows = "{\"file\":\"specs/open/features/476-x/plan.md\",\"bytes\":3}\nno row\n";
        let all =
            format!("{{\"file\":\"specs/open/features/476-x/plan-done.md\",\"bytes\":9}}\n{rows}");
        let baseline = root.join(BASELINE);
        std::fs::write(&baseline, &all).unwrap();
        let held = || std::fs::read_to_string(&baseline).unwrap();
        // in no repository
        remove(&file("plan-done.md")).unwrap();
        assert_eq!(held(), all);
        // a pool tree's `.git` is a file
        std::fs::write(root.join(".git"), "gitdir: elsewhere\n").unwrap();
        remove(&file("tasks-done.md")).unwrap();
        assert_eq!(held(), all);
        let gone = file("plan-done.md");
        remove(&gone).unwrap();
        assert_eq!(held(), rows);
        assert!(!gone.exists());
        // a row that names it by its feature's number is its row too
        std::fs::write(
            &baseline,
            all.replace("specs/open/features/476-x/plan-done", "F476/plan-done"),
        )
        .unwrap();
        remove(&file("plan-done.md")).unwrap();
        assert_eq!(held(), rows);
        std::fs::remove_file(&baseline).unwrap();
        remove(&file("plan.md")).unwrap();
        assert!(!baseline.exists());
        // a file already gone is said
        assert!(remove(&gone).unwrap_err().contains("plan-done.md"));
    }

    // Behind the link that the settings' folder leaves, git adds nothing by the old path, and the row would come out unstaged. The tree is
    // one whose baseline stands there still.
    #[test]
    fn a_row_taken_out_is_staged_once_its_folder_has_moved() {
        let dir = TempDir::new("size-row-moved");
        let root = dir.path();
        let git = |args: &[&str]| super::super::git(root, args).unwrap();
        git(&["init", "-q"]);
        std::fs::create_dir_all(root.join(".settings")).unwrap();
        std::fs::create_dir_all(root.join("docs")).unwrap();
        std::os::unix::fs::symlink("../.settings", root.join("docs/settings")).unwrap();
        std::fs::write(root.join("a.md"), "x\n").unwrap();
        let here = root.join(".settings/md-size-baseline.jsonl");
        std::fs::write(here, "{\"file\":\"a.md\",\"bytes\":3}\n").unwrap();
        git(&["add", "-A"]);
        remove(&root.join("a.md")).unwrap();
        let staged = git(&["show", ":.settings/md-size-baseline.jsonl"]);
        assert!(staged.status.success() && staged.stdout.is_empty());
    }
}
