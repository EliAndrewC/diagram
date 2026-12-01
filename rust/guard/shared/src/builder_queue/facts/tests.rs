//! `facts`' own tests (472 T12): its batched reads, held to what the reads they replaced answered.

use std::collections::BTreeSet;
use std::path::Path;

use super::{held_by, spec_text, spec_texts};
use crate::tempdir::TempDir;

fn set(ids: &[&str]) -> BTreeSet<String> {
    ids.iter().map(|t| (*t).to_owned()).collect()
}

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn git(root: &Path, args: &[&str]) {
    let ran = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .output()
        .unwrap();
    assert!(ran.status.success(), "{args:?}");
}

/// 472 T12: `held_by` answers as `git merge-base --is-ancestor` answers each commit - an ancestor and the rev itself held, a
/// commit past the rev, an unknown name and an empty one not, a rev git cannot read holding none - each as it was asked, an
/// abbreviated name too; and `spec_texts` reads each spec as `spec_text` does, at `staged` and otherwise, in the dirs' order.
#[test]
fn held_by_answers_each_commit_as_is_ancestor_does_and_spec_texts_as_spec_text_does() {
    let tmp = TempDir::new("queue-held-by");
    let clone = tmp.join("clone");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q"]);
    let head = || {
        let o = std::process::Command::new("git")
            .arg("-C")
            .arg(&clone)
            .args(["rev-parse", "HEAD"])
            .output()
            .unwrap();
        String::from_utf8(o.stdout).unwrap().trim().to_owned()
    };
    let (a, b) = ("specs/1-a", "specs/2-b");
    put(&clone.join(a).join("spec.md"), "one\n");
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "one"]);
    let one = head();
    put(&clone.join(b).join("spec.md"), "two\n");
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "two"]);
    let two = head();
    git(&clone, &["update-ref", "refs/heads/develop", &two]);
    git(&clone, &["commit", "-q", "--allow-empty", "-m", "three"]);
    let three = head();
    let unknown = "0123456789abcdef0123456789abcdef01234567";
    let asked = [
        one.as_str(),
        &two[..10],
        three.as_str(),
        unknown,
        "no-such",
        "",
    ];
    let holding = held_by(&clone, &asked, "refs/heads/develop");
    assert_eq!(holding, set(&[&one, &two[..10]]));
    for c in asked {
        let is = !c.is_empty()
            && std::process::Command::new("git")
                .arg("-C")
                .arg(&clone)
                .args(["merge-base", "--is-ancestor", c, "refs/heads/develop"])
                .output()
                .unwrap()
                .status
                .success();
        assert_eq!(holding.contains(c), is, "{c}");
    }
    assert!(held_by(&clone, &asked, "refs/heads/nothing").is_empty());
    assert!(held_by(&clone, &[unknown], "refs/heads/develop").is_empty());
    assert!(held_by(&clone, &[], "refs/heads/develop").is_empty());
    // spec_texts: the clone's files, then staging's at staged, each as spec_text reads it
    let dirs = vec![clone.join(b), clone.join(a), clone.join("specs/3-none")];
    git(&clone, &["update-ref", "refs/heads/staging", &one]);
    put(&clone.join(a).join("spec.md"), "one, edited\n");
    let each = || -> Vec<String> { dirs.iter().map(|d| spec_text(d, "spec.md")).collect() };
    assert_eq!(
        spec_texts(&dirs, "spec.md"),
        vec!["two\n", "one, edited\n", ""]
    );
    assert_eq!(spec_texts(&dirs, "spec.md"), each());
    put(
        &clone.join("dev/switches.json"),
        "{\"hand-in-base\": {\"state\": \"staged\"}}\n",
    );
    assert_eq!(spec_texts(&dirs, "spec.md"), vec!["", "one\n", ""]);
    assert_eq!(spec_texts(&dirs, "spec.md"), each());
    assert!(spec_texts(&[], "spec.md").is_empty());
}
