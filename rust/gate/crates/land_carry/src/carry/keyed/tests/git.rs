// The driver under the real git, by the tree's own `.gitattributes`: which files it is asked for, and what git makes of its exits.

use std::path::Path;
use std::process::Command;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_land_base::testkit::repo;

use super::super::driver;
use super::{words, BLOCKS, INDEX, MESSAGES, QUEUE};

// `files` as the base, ours and theirs hold them, theirs merged into ours with a driver that keeps the three sides it is given and exits
// 1, as a rule that stops: the paths git leaves unmerged.
fn stopped(root: &Path, files: &[(&str, [&str; 3])]) -> String {
    let own = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../.gitattributes");
    put(
        root,
        ".gitattributes",
        &std::fs::read_to_string(own).unwrap(),
    );
    let commit = |side: usize, subject: &str| {
        for (path, texts) in files {
            put(root, path, texts[side]);
        }
        git(root, &["add", "-A"]);
        git(root, &["commit", "-qm", subject]);
    };
    commit(0, "the base");
    git(root, &["checkout", "-qb", "theirs"]);
    commit(2, "theirs");
    git(root, &["checkout", "-q", "main"]);
    commit(1, "ours");
    let keep = "n=$(basename %P); cp %O $n.o; cp %A $n.a; cp %B $n.b; exit 1";
    git(root, &["config", "merge.keyed.driver", keep]);
    let merge = Command::new("git")
        .args(["merge", "-q", "--no-edit", "theirs"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(!merge.status.success());
    git(root, &["diff", "--name-only", "--diff-filter=U"])
}

// B7's shape, the index and its blocks together, in a merge of `staging` and no carry, with a queue and the messages beside them. Catches
// a file that `.gitattributes` does not name, and a stop that git would take for a merge.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn a_merge_asks_the_driver_of_each_file_and_its_stop_leaves_the_path_unmerged() {
    let (_dir, root) = repo("keyed-driver-git");
    let row = |key: &str| format!("{{\n \"{key}\": {{\n  \"note\": \"n\"\n }}\n}}\n");
    let files = [
        (INDEX, ["{}\n", &*row("a"), &*row("b")]),
        (
            BLOCKS,
            ["{}\n", "{\n\"a\": \"A\"\n}\n", "{\n\"b\": \"B\"\n}\n"],
        ),
        (MESSAGES, ["key\n", "key\na\tPASS\n", "key\nb\tPASS\n"]),
        (QUEUE, ["# q\n", "# q\nT1 fix\n", "# q\nT2 fix\n"]),
    ];
    let unmerged = stopped(&root, &files);
    for (path, [_, ours, _]) in files {
        assert!(unmerged.lines().any(|l| l == path), "{path}: {unmerged}");
        assert_eq!(std::fs::read_to_string(root.join(path)).unwrap(), ours);
        let name = path.rsplit('/').next().unwrap();
        let kept = |side: &str| {
            root.join(format!("{name}.{side}"))
                .to_string_lossy()
                .into_owned()
        };
        let r = driver(&words(&[&kept("o"), &kept("a"), &kept("b"), path]));
        assert_eq!((r.code, &*r.stderr), (0, ""), "{path}");
        let merged = std::fs::read_to_string(kept("a")).unwrap();
        assert!(merged.len() > ours.len(), "{path}: {merged}");
    }
}
