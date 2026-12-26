// A SPEC HELD BACK OVER SEVERAL BUILDER STARTS (S1093). The coordinator's tree holds a feature's amended spec and a new feature's draft.
// Each builder start files the tree beside itself: the first files the amendment and holds the draft back, the second finds nothing new,
// `staging` then takes the amended spec in other words, and the third neither stops on that spec nor touches the draft.

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_land_filing::file_staged::file_beside;

use super::{World, STAGING};

const SPEC: &str = "specs/open/features/900-flow/spec.md";
const DRAFT: &str = "specs/901-next/spec.md";

// Asserts FILING_REPLAYED_NEVER_MERGED.held_place_by_ref.
#[test]
fn a_held_draft_stops_no_later_start_s_filing_once_staging_changes_what_was_filed_beside_it() {
    let w = World::new("flow-held-place");
    let c = &w.coordinator;
    let spec = git(c, &["show", &format!("HEAD:{SPEC}")]);
    let draft = "# Feature 901\n\n**Status**: Draft\n**Affects**: tooling\n";
    let amended = format!("{spec}\n## Amendment 1\n\nEvery ident declares it.\n");
    for (rel, text) in [(SPEC, amended.as_str()), (DRAFT, draft)] {
        put(c, rel, text);
        git(c, &["add", "-A"]);
        git(c, &["commit", "-qm", rel]);
    }
    let head = git(c, &["rev-parse", "HEAD"]);
    let start = || {
        let said = file_beside(c, &head);
        assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
        said.stdout
    };
    let at = |rel: &str| git(&w.root, &["show", &format!("{STAGING}:{rel}")]);
    w.file_tasks(&|text| text.replace("the flow's second task", "a task, once"));
    assert!(start().contains("specs/901-next"));
    assert!(at(SPEC).ends_with("declares it."));
    assert!(start().contains("every change it holds is held back"));
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    let other = amended.replace("declares it.", "declares its enforcement.");
    put(&lane, SPEC, &other);
    git(&lane, &["commit", "-qam", "900: reworded"]);
    git(&lane, &["update-ref", STAGING, "HEAD"]);
    start();
    assert_eq!(at(SPEC), other.trim());
    let held = git(&w.root, &["ls-tree", "--name-only", STAGING, "--", DRAFT]);
    assert_eq!(held, "");
    assert_eq!(git(c, &["rev-parse", "HEAD"]), head);
    assert_eq!(std::fs::read_to_string(c.join(DRAFT)).unwrap(), draft);
}
