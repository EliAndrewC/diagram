// The settings folder's two names: `docs/settings/`, where it has stood, and `.settings/`, where it moved whole behind a link left at the
// old path (F503 FR-027), and the lists that stood in it and go beside the tools that read them ([`HOMES`], F503 FR-024). A settings
// file opened by its old path is found through that link; a list is opened by [`at`]. Git follows no link: `git show <commit>:<path>`
// and `git add` know a file by the folder that commit or index holds, and a changed path is listed by the new name alone. So what asks
// git for such a file, or compares a path's text, asks here. Once no reader is left on the old path, the link and this file go.

use std::borrow::Cow;
use std::path::{Path, PathBuf};

pub const OLD: &str = "docs/settings";
pub const NEW: &str = ".settings";

pub const CLAIMS_DEFERRED: &str = "rust/gate/crates/claims/claims-deferred.json";
pub const LEDGER_READERS: &str = "rust/gate/crates/checks/ledger-readers.jsonl";
pub const RATCHETS: &str = "rust/gate/crates/tree/ratchets.json";
pub const WORK_BUDGET: &str = "rust/gate/crates/trials/work-budget.json";

// Each list that is no setting: its file in the settings folder, where it stands beside its tool, and whether it stands there today.
// One that does not yet is read at either place by this build. It moves once develop's shared build does the same: that build reads
// four of these in every filing onto `staging` and `builder-steps.json` at every promotion (`make builder-steps`), and finding none it
// would refuse work that is right.
const HOMES: [(&str, &str, bool); 9] = [
    ("claims-deferred.json", CLAIMS_DEFERRED, true),
    ("ledger-readers.jsonl", LEDGER_READERS, true),
    ("ratchets.json", RATCHETS, true),
    ("work-budget.json", WORK_BUDGET, true),
    (
        "builder-steps.json",
        "rust/gate/crates/checks/builder-steps.json",
        false,
    ),
    (
        "md-rolling.jsonl",
        "rust/gate/crates/checks/md-rolling.jsonl",
        false,
    ),
    (
        "md-size-baseline.jsonl",
        "rust/gate/crates/checks/md-size-baseline.jsonl",
        false,
    ),
    (
        "process-citation-baseline.jsonl",
        "rust/gate/crates/process_checks/process-citation-baseline.jsonl",
        false,
    ),
    (
        "tested-behaviors-baseline.jsonl",
        "rust/gate/crates/process_checks/tested-behaviors-baseline.jsonl",
        false,
    ),
];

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

// Every name `path` has had, the one it stands by first: a list's three, a settings file's two, any other path's one.
#[must_use]
pub fn names(path: &str) -> Vec<String> {
    let rest = inside(path, OLD).or_else(|| inside(path, NEW));
    let file = rest.and_then(|r| r.strip_prefix('/'));
    let list = HOMES
        .iter()
        .find(|(name, home, _)| path == *home || file == Some(*name));
    match (list, rest) {
        (Some((name, home, there)), _) => {
            let mut all = vec![format!("{OLD}/{name}"), format!("{NEW}/{name}")];
            all.insert(if *there { 0 } else { 2 }, (*home).to_owned());
            all
        }
        (None, Some(rest)) => vec![format!("{OLD}{rest}"), format!("{NEW}{rest}")],
        (None, None) => vec![path.to_owned()],
    }
}

// The other names of a settings file or a list; none for any other path.
#[must_use]
pub fn others(path: &str) -> Vec<String> {
    names(path).into_iter().filter(|n| n != path).collect()
}

// Whether `file`, an absolute path or one given a leading `/`, is the settings file or list `name` of some tree, by any of its names.
#[must_use]
pub fn is_file(file: &str, name: &str) -> bool {
    names(&format!("{NEW}/{name}"))
        .iter()
        .any(|path| file.ends_with(&format!("/{path}")))
}

// `path` by the name the code's own lists hold; a path that is no setting's and no list's as it is.
#[must_use]
pub fn named(path: &str) -> Cow<'_, str> {
    let name = names(path).swap_remove(0);
    if name == path {
        Cow::Borrowed(path)
    } else {
        Cow::Owned(name)
    }
}

// `path` as git knows it in the tree at `root`: by the name that stands there, never one past the link, which `git add` refuses.
#[must_use]
pub fn tracked(root: &Path, path: &str) -> String {
    let linked = root.join(OLD).is_symlink();
    let mut all = names(path);
    all.retain(|name| !linked || inside(name, OLD).is_none());
    let found = all.iter().position(|name| root.join(name).exists());
    all.swap_remove(found.unwrap_or(0))
}

// Where the tree at `root` holds `path`: under the first of its names that stands, else under the one it is to stand by.
#[must_use]
pub fn at(root: &Path, path: &str) -> PathBuf {
    let mut all: Vec<PathBuf> = names(path).iter().map(|name| root.join(name)).collect();
    let found = all.iter().position(|file| file.exists());
    all.swap_remove(found.unwrap_or(0))
}

// What `read` finds of `path` in a commit, a settings file or a list asked for by its other names where the commit has none by the
// one given.
pub fn either<T>(path: &str, read: impl Fn(&str) -> Option<T>) -> Option<T> {
    read(path).or_else(|| others(path).iter().find_map(|name| read(name)))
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
            assert_eq!([others(old), others(new)], [[new], [old]]);
        }
        for path in [
            "docs/settings.md",
            ".settings-old/a",
            "docs/a",
            "x/.settings/a",
        ] {
            assert!(!holds(path) && others(path).is_empty(), "{path}");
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

    // A list is one file under its three names, moved or still to move, and is found wherever a tree holds it.
    #[test]
    fn a_list_is_known_by_its_home_and_by_both_old_names() {
        for (name, home, there) in HOMES {
            let (old, new) = (format!("{OLD}/{name}"), format!("{NEW}/{name}"));
            let first = if there { home } else { &old };
            let dir = l7r_os::tempdir::TempDir::new("settings-list");
            let root = dir.path();
            assert_eq!(at(root, &new), root.join(first));
            assert_eq!(tracked(root, &new), first);
            for path in [old.as_str(), &new, home] {
                assert_eq!(named(path), first);
                assert_eq!(others(path).len(), 2, "{path}");
                assert!(is_file(&format!("/t/{path}"), name), "{path}");
                let file = root.join(path);
                std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                std::fs::write(&file, "x").unwrap();
                assert_eq!(at(root, first), file);
                assert_eq!(tracked(root, first), path);
                std::fs::remove_file(&file).unwrap();
            }
            assert!(!is_file(&format!("/t/x{home}"), name) && !holds(home));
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

    // The name given is asked first, the others only where it finds nothing; a path that is no setting's is asked once.
    #[test]
    fn a_commit_is_asked_by_every_name() {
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
        let was = ["docs/settings/ratchets.json", ".settings/ratchets.json"];
        let all = calls(&[RATCHETS, was[0], was[1]]);
        assert_eq!(asked(RATCHETS, was[1]), (true, all));
    }
}
