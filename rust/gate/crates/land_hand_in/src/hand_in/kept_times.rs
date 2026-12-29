// The work's sources keep their times across a lost swap's carry. The carry checks the new tip out, which takes the work's files
// back to the base's, and writes them again, each at the time of its writing. Cargo and the launcher (`karo-gate.sh`'s `stale`) read
// a source newer than the build as a change. So where the lists are owed again (`generated.rs`), a tool the work changes would be
// built again from the very bytes it was built from, for minutes in which `staging` moves on and the next swap is lost.
//
// Only a file whose bytes are the same is put back; one the new tip changed too keeps its new time and owes its build. This is safe
// at a carry alone: the tree is the hand-in's, whose steps run one after another, so no build of it reads the base's text between
// the checkout and here.

use std::fs::{read, File};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use karo_text::given_times;

use super::super::unfinished::lines;
use super::must;

// A source as it stood: its path, its bytes and its time.
pub struct Kept {
    path: PathBuf,
    bytes: Vec<u8>,
    time: SystemTime,
}

// The files under `rust/` the commit `sha` changes, as they stand in `tree`; one it deletes is none.
pub fn read_kept(tree: &Path, sha: &str) -> Result<Vec<Kept>, String> {
    let parent = format!("{sha}^");
    let diff = [
        "diff",
        "--no-renames",
        "--name-only",
        &parent,
        sha,
        "--",
        "rust",
    ];
    let kept = |p: String| {
        let path = tree.join(p);
        let time = path.metadata().and_then(|m| m.modified()).ok()?;
        let bytes = read(&path).ok()?;
        Some(Kept { path, bytes, time })
    };
    Ok(lines(&must(tree, &diff)?)
        .into_iter()
        .filter_map(kept)
        .collect())
}

// Each of `kept` that holds the same bytes given its time again; one that cannot be is left newer, and owes its build.
pub fn put_back(tree: &Path, kept: &[Kept]) {
    let again = |k: &&Kept| {
        let file = File::options().append(true).open(&k.path);
        read(&k.path).is_ok_and(|now| now == k.bytes)
            && file.and_then(|f| f.set_modified(k.time)).is_ok()
    };
    let given = kept.iter().filter(again).map(|k| k.path.clone());
    given_times::note(tree, &given.collect::<Vec<_>>());
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, SystemTime};

    use karo_gate_core::ci::fixtures::{git, held_repo, put};
    use karo_text::given_times::LIST;

    // Would catch a carry that leaves the work's sources newer than the build made of them, and one that hides a change from it: a
    // source written again with its own bytes has its time back; one the new tip changed too, one gone and one outside `rust/` have
    // not.
    #[test]
    fn a_source_written_again_as_it_was_keeps_its_time_and_a_changed_one_does_not() {
        let root = held_repo("hand-in-kept-times");
        let all = [
            "rust/same.rs",
            "rust/changed.rs",
            "rust/gone.rs",
            "docs/a.md",
        ];
        let old = SystemTime::now() - Duration::from_secs(3600);
        for rel in all {
            put(&root, rel, "one\n");
            let file = std::fs::File::options().append(true).open(root.join(rel));
            file.unwrap().set_modified(old).unwrap();
        }
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "the work"]);
        let kept = super::read_kept(&root, "HEAD").unwrap();
        for rel in all {
            put(&root, rel, "one\n");
        }
        put(&root, "rust/changed.rs", "two\n");
        std::fs::remove_file(root.join("rust/gone.rs")).unwrap();
        super::put_back(&root, &kept);
        let time = |rel: &str| root.join(rel).metadata().unwrap().modified().unwrap();
        assert_eq!(time("rust/same.rs"), old);
        // the launchers are told of it, and of no other
        let given = std::fs::read_to_string(root.join(".git").join(LIST)).unwrap();
        assert!(given.ends_with(" rust/same.rs\n") && given.lines().count() == 1);
        assert!(time("rust/changed.rs") > old);
        assert!(time("docs/a.md") > old);
        assert!(!root.join("rust/gone.rs").exists());
    }
}
