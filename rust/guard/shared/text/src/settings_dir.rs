// The settings folder's two names: `docs/settings/`, where it has stood, and `.settings/`, where it moves whole behind a link left at the
// old path (F503 FR-027). A file opened by its old path is found through that link. Git does not follow it: `git show <commit>:<path>`
// and `git add` know a file by the folder that commit or index holds, and a changed path is listed by the new name alone. So what asks
// git for a settings file, or compares a path's text, asks here. Once no reader is left on the old path, the link and this file go.

use std::borrow::Cow;
use std::path::Path;

pub const OLD: &str = "docs/settings";
pub const NEW: &str = ".settings";

// What follows `dir` in `path`: "" for the folder itself, else from its `/`.
fn inside<'p>(path: &'p str, dir: &str) -> Option<&'p str> {
    path.strip_prefix(dir)
        .filter(|rest| rest.is_empty() || rest.starts_with('/'))
}

// Whether `path`, from the tree's top, is the settings folder or lies in it, by either name.
#[must_use]
pub fn holds(path: &str) -> bool {
    inside(path, OLD).or_else(|| inside(path, NEW)).is_some()
}

// Whether `file`, an absolute path or one given a leading `/`, is the settings file `name` of some tree, by either name.
#[must_use]
pub fn is_file(file: &str, name: &str) -> bool {
    [OLD, NEW]
        .iter()
        .any(|dir| file.ends_with(&format!("/{dir}/{name}")))
}

// `path` by the old name, which the code's own lists still hold; any other path as it is.
#[must_use]
pub fn named(path: &str) -> Cow<'_, str> {
    inside(path, NEW).map_or(Cow::Borrowed(path), |rest| {
        Cow::Owned(format!("{OLD}{rest}"))
    })
}

// A settings path by its other name; None for a path that is no setting's.
#[must_use]
pub fn other(path: &str) -> Option<String> {
    inside(path, OLD)
        .map(|rest| format!("{NEW}{rest}"))
        .or_else(|| inside(path, NEW).map(|rest| format!("{OLD}{rest}")))
}

// `path` as git knows it in the tree at `root`: by the new name where the old folder is a link, which `git add` refuses to go past.
#[must_use]
pub fn tracked(root: &Path, path: &str) -> String {
    match inside(path, OLD) {
        Some(rest) if root.join(OLD).is_symlink() => format!("{NEW}{rest}"),
        _ => path.to_owned(),
    }
}

// What `read` finds of `path` in a commit, a settings file asked for by its other name where the commit has none by the one given.
pub fn either<T>(path: &str, read: impl Fn(&str) -> Option<T>) -> Option<T> {
    read(path).or_else(|| read(&other(path)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    // A folder whose name only begins like the settings' is another folder, and a path that is no setting's is left as it is.
    #[test]
    fn a_settings_path_is_known_by_both_names_and_no_other_path_is() {
        for (old, new) in [
            (OLD, NEW),
            ("docs/settings/", ".settings/"),
            ("docs/settings/a.json", ".settings/a.json"),
            ("docs/settings/sheets/b.md", ".settings/sheets/b.md"),
        ] {
            assert!(holds(old) && holds(new), "{old}");
            assert_eq!([named(old), named(new)], [old, old]);
            assert_eq!(
                [other(old).as_deref(), other(new).as_deref()],
                [Some(new), Some(old)]
            );
        }
        for path in [
            "docs/settings.md",
            ".settings-old/a",
            "docs/a",
            "x/.settings/a",
        ] {
            assert!(!holds(path) && other(path).is_none(), "{path}");
            assert_eq!(named(path), path);
        }
        for (file, is) in [
            ("/t/docs/settings/a.json", true),
            ("/t/.settings/a.json", true),
            ("/t/settings/a.json", false),
            ("/t/x.settings/a.json", false),
            ("/t/.settings/b.json", false),
        ] {
            assert_eq!(is_file(file, "a.json"), is, "{file}");
        }
    }

    // Before the move the old name is git's, after it the new one; no path but a setting's changes.
    #[test]
    fn a_tree_s_git_name_follows_the_link() {
        let dir = l7r_os::tempdir::TempDir::new("settings-dir");
        let root = dir.path();
        std::fs::create_dir_all(root.join(OLD)).unwrap();
        assert_eq!(tracked(root, "docs/settings/a"), "docs/settings/a");
        std::fs::rename(root.join(OLD), root.join(NEW)).unwrap();
        std::os::unix::fs::symlink("../.settings", root.join(OLD)).unwrap();
        assert_eq!(tracked(root, "docs/settings/a"), ".settings/a");
        assert_eq!(tracked(root, ".settings/a"), ".settings/a");
        assert_eq!(tracked(root, "docs/a"), "docs/a");
    }

    // The name given is asked first, the other only where it finds nothing; a path that is no setting's is asked once.
    #[test]
    fn a_commit_is_asked_by_either_name() {
        let asked = |path: &str, has: &str| {
            let calls = std::cell::RefCell::new(Vec::new());
            let got = either(path, |p| {
                calls.borrow_mut().push(p.to_owned());
                (p == has).then_some(())
            });
            (got.is_some(), calls.into_inner())
        };
        let (old, new) = ("docs/settings/a", ".settings/a");
        let calls = |paths: &[&str]| paths.iter().map(|p| (*p).to_owned()).collect::<Vec<_>>();
        assert_eq!(asked(old, old), (true, calls(&[old])));
        assert_eq!(asked(old, new), (true, calls(&[old, new])));
        assert_eq!(asked(new, old), (true, calls(&[new, old])));
        assert_eq!(asked(old, ""), (false, calls(&[old, new])));
        assert_eq!(asked("docs/a", ""), (false, calls(&["docs/a"])));
    }
}
