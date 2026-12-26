// A filing that stops on a path under a feature's `archive/` names the archive's route, `git merge --abort` and then
// `make archive-split F=<feature>`, and never "merge it by hand": a hand merge of an archive renumbers its parts and can leave an
// `index.json` that is not JSON.

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::super::branches::STAGING;
use super::super::archive_stop::feature;
use super::super::file;
use super::{World, STAGED};

const PART: &str = "specs/open/features/451-x/archive/notes.md";

#[test]
fn a_merge_stopped_on_an_archive_path_names_the_archive_route_not_a_hand_merge() {
    let w = World::new("file-staged-archive-stop", STAGED);
    put(&w.root, PART, "a\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the archive"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    let held = w.hand_in(&[(PART, "b\n")]);
    put(&w.root, PART, "c\n");
    let said = file(&w.root, "the clone's archive", &[PART.to_owned()], None);
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(said.stderr.contains(PART), "{}", said.stderr);
    let route = "merge --abort, then make archive-split F=451 there (it writes the parts and index.json whole)";
    assert!(said.stderr.contains(route), "{}", said.stderr);
    assert!(!said.stderr.contains("merge it by hand"), "{}", said.stderr);
    assert_eq!(w.rev(STAGING), held);
}

#[test]
fn only_a_path_under_a_feature_s_archive_is_an_archive_stop() {
    let of = |s: &str| feature(&[s.to_owned()]);
    assert_eq!(
        of("specs/open/features/477-lane/archive/INDEX.md (no rule merges it)"),
        Some("477".to_owned())
    );
    assert_eq!(
        of("specs/open/features/477-lane/archive/parts/001.md"),
        Some("477".to_owned())
    );
    assert_eq!(
        of("specs/open/features/477-lane/archive (a directory)"),
        None
    );
    assert_eq!(
        of("specs/open/features/477-lane/plan-done.md (no rule merges it)"),
        None
    );
    assert_eq!(of(""), None);
}
