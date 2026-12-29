// The files of a tree that the gate gave an older time on purpose, because the build made at that time read the same code
// (`same_code.rs`, `built_times.rs`, `kept_times.rs`), each with its two times: the one it was given and the system's own time of
// that change. A launcher takes any other file that stands at a time from before its last change for one put back by hand, and gives
// it a new one (`scripts/hooks/lib/put-back.sh`, which reads these lines: change both). No command sets the second time, so a file
// changed since in any way no longer fits its line.
// PROCESS: BUILDER_TREES_FROM_POOL.put_back_file_compiled

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use crate::layout;

// The list, in the tree's own git directory.
pub const LIST: &str = "given-times";

// A file's two times to the nanosecond, which the launchers read by `find`, since the container's `stat` rounds them (S1749); none for one
// that is gone.
fn times(path: &Path) -> Option<String> {
    let m = path.metadata().ok()?;
    Some(format!(
        "{}.{:09} {}.{:09}",
        m.mtime(),
        m.mtime_nsec(),
        m.ctime(),
        m.ctime_nsec()
    ))
}

// `given`, files of `tree` just given an older time, added to its list; a line that no longer fits its file is dropped. One that cannot
// be written costs a compile and no more.
pub fn note(tree: &Path, given: &[PathBuf]) {
    if given.is_empty() {
        return;
    }
    let file = layout::own_git_dir(tree).join(LIST);
    let old = std::fs::read_to_string(&file).unwrap_or_default();
    let fits = |line: &str| {
        let (at, path) = line
            .match_indices(' ')
            .nth(1)
            .map(|(i, _)| line.split_at(i))?;
        let path = path[1..].to_owned();
        (times(&tree.join(&path))? == at).then(|| (path, at.to_owned()))
    };
    let mut all: BTreeMap<String, String> = old.lines().filter_map(fits).collect();
    all.extend(given.iter().filter_map(|p| {
        let path = p.strip_prefix(tree).ok()?.to_str()?.to_owned();
        Some((path, times(p)?))
    }));
    let text = all.iter().fold(String::new(), |mut text, (path, at)| {
        let _ = writeln!(text, "{at} {path}");
        text
    });
    let new = file.with_extension(format!("new-{}", std::process::id()));
    let _ = std::fs::write(&new, text).and_then(|()| std::fs::rename(&new, &file));
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, SystemTime};

    use super::{note, times, LIST};

    // Would catch a file the gate gave its old time left off the list, and so compiled for nothing by the next launcher; and one changed
    // since kept on it, whose new text a launcher would then never compile.
    // Asserts BUILDER_TREES_FROM_POOL.put_back_file_compiled.
    #[test]
    fn the_list_holds_the_files_given_and_drops_one_changed_since() {
        let tree = std::env::temp_dir().join(format!("karo-given-times-{}", std::process::id()));
        let list = tree.join(".git").join(LIST);
        std::fs::create_dir_all(tree.join(".git")).unwrap();
        let old = SystemTime::now() - Duration::from_secs(60);
        let give = |name: &str| {
            let path = tree.join(name);
            std::fs::write(&path, name).unwrap();
            let file = std::fs::File::options().append(true).open(&path).unwrap();
            file.set_modified(old).unwrap();
            path
        };
        note(&tree, &[]);
        assert!(!list.exists());
        let (a, b) = (give("a b.rs"), give("c.rs"));
        note(&tree, &[a.clone(), b.clone(), tree.join("gone.rs")]);
        let line = |p: &std::path::Path, name: &str| format!("{} {name}\n", times(p).unwrap());
        let both = line(&a, "a b.rs") + &line(&b, "c.rs");
        assert_eq!(std::fs::read_to_string(&list).unwrap(), both);
        // written again and given the same time by hand: the time of the change tells
        std::thread::sleep(Duration::from_millis(20));
        give("c.rs");
        let d = give("d.rs");
        note(&tree, std::slice::from_ref(&d));
        let left = line(&a, "a b.rs") + &line(&d, "d.rs");
        assert_eq!(std::fs::read_to_string(&list).unwrap(), left);
        std::fs::remove_dir_all(&tree).unwrap();
    }
}
