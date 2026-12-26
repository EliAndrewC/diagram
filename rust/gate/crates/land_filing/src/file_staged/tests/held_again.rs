// A draft held back over several filings (S1093): what was filed beside it is not laid again, though a filing between found nothing new
// and `staging` has since taken the filed file in other words.

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::super::branches::STAGING;
use super::super::file_from;
use super::super::kept_ref::REF;
use super::{hand_in_at, World, FAITHFUL_SPEC, STAGED};

const SPEC: &str = "specs/open/features/479-p/spec.md";
const DRAFT: &str = "specs/open/features/467-a/spec.md";

// Catches the clone's place dropped by a filing whose every change is held back: the next one would lay the filed spec again and stop on it.
// Asserts FILING_REPLAYED_NEVER_MERGED.held_place_by_ref.
#[test]
fn a_filing_with_everything_held_keeps_the_place_so_a_filed_spec_changed_on_staging_stops_nothing()
{
    let w = World::new("file-staged-held-idle", STAGED);
    let committed = |rel: &str, text: &str, subject: &str| {
        put(&w.root, rel, text);
        git(&w.root, &["add", "-A"]);
        git(&w.root, &["commit", "-qm", subject]);
    };
    committed(SPEC, FAITHFUL_SPEC, "479: FAITHFUL");
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    let amended = format!("{FAITHFUL_SPEC}\n## Amendment 1\n\nEvery ident declares it.\n");
    let draft = "# Feature\n\n**Status**: Draft\n**Affects**: tooling\n";
    committed(SPEC, &amended, "479: amendment 1");
    committed(DRAFT, draft, "467: drafted");
    let own = w.rev("HEAD");
    // staging past the clone's line, so that the clone's commits are replayed and not taken as they stand
    hand_in_at(&w.tool, &[("rust/handed.rs", "fn h() {}\n")]);
    let filed = || {
        let said = file_from(&w.tool, &own);
        assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
        said.stdout
    };
    filed();
    let kept = w.rev(REF);
    // the next builder start's filing: only the draft is left, and it is held
    let said = filed();
    assert!(
        said.contains("every change it holds is held back"),
        "{said}"
    );
    assert_eq!(w.rev(REF), kept);
    // staging takes the filed spec in other words
    let other = amended.replace("declares it.", "declares its enforcement.");
    hand_in_at(&w.tool, &[(SPEC, &other)]);
    filed();
    let on_staging = git(&w.root, &["show", &format!("{STAGING}:{SPEC}")]);
    assert_eq!(on_staging, other.trim());
    let drafts = git(&w.root, &["ls-tree", "--name-only", STAGING, "--", DRAFT]);
    assert_eq!(drafts, "");
    // the clone and its draft untouched
    assert_eq!(w.rev("HEAD"), own);
    assert_eq!(std::fs::read_to_string(w.root.join(DRAFT)).unwrap(), draft);
}
