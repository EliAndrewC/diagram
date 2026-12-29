// The tree's changed paths by the real git, which quotes a name that is not ASCII; the git in memory does not.

use karo_gate_core::ci::fixtures::{git, put, scratch};

// Would catch a tracked file listed by its quoted name, which starts with no folder the readers of the list know.
#[test]
fn a_changed_name_that_is_not_ascii_is_read_unquoted() {
    let dir = scratch("wording-name-not-ascii");
    git(&dir, &["init", "-q", "-b", "main"]);
    git(&dir, &["config", "user.email", "t@t"]);
    git(&dir, &["config", "user.name", "t"]);
    let entry = "map-data/interactive/assets/glossary/20000/20701-shōen.json";
    put(&dir, entry, "{}\n");
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-qm", "base"]);
    put(&dir, entry, "{\"a\": 1}\n");
    let paths = super::super::super::changed::against(&dir, "HEAD");
    assert_eq!(paths, [entry.to_owned()]);
}
