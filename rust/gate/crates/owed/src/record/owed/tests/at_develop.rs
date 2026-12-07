//! A unit answered only at `develop`'s content (477 T127): lane-280's record gate refused source-reader:0359#oishi-...-2 at attempts
//! 3-5 while its answer stood at the coordinator's originals page 86d8ba3371 and the batch held 8911e1e6df, the refusal never saying
//! so. `--unanswered` now opens with the words the lane reads and the files that differ, and marks the unit.

use l7r_gate_core::record::units::AT_DEVELOP;

use super::{git, put, record, run, store, units, write_answer};
use crate::record::testkit::NOTES;

const DEVELOP: &str = "refs/heads/develop";

/// The note `k` with the link `href`: the quote-check unit on it owed against the base's.
fn note(href: &str) -> String {
    format!("<ol>\n<li data-note=\"k\">\"a passage\" <a href=\"{href}\"><code>key-a</code></a></li>\n<li data-note=\"t\">\"the hedge\" \u{300c}\u{57a3}\u{6839}\u{300d} (translated)<span class=\"orig\" data-orig=\"o1\"></span></li>\n<li data-note=\"z\">no publicly readable source</li>\n</ol>\n")
}

/// The record with HEAD holding the note at `e.org/b` (the batch's older content) and `develop` one commit on, at `e.org/c`; the
/// base's commit.
fn frozen_before(tag: &str) -> (crate::checks::TempDir, String) {
    let root = record(tag);
    let base = git(&root, &["rev-parse", "HEAD"]);
    put(&root, NOTES, &note("https://e.org/b"));
    super::commit(&root, "the batch's content");
    git(&root, &["checkout", "-q", "-b", "develop"]);
    put(&root, NOTES, &note("https://e.org/c"));
    super::commit(&root, "develop's fix");
    git(&root, &["checkout", "-q", "-"]);
    (root, base)
}

#[test]
fn a_unit_answered_only_at_develop_s_content_is_said_so_naming_the_file() {
    let (root, base) = frozen_before("owed-at-develop");
    let before = run(&root, &["--unanswered"]).stdout;
    assert!(before.contains("quote-check:0094#k"), "{before}");
    assert!(!before.contains(AT_DEVELOP), "{before}");
    // every unit answered at develop's content, as the coordinator's session answered lane-280's
    let s = store(&root);
    let theirs = units(&root, Some(&base), Some(DEVELOP), &["record"], "").unwrap();
    for u in &theirs {
        write_answer(&s, &u.slug, &u.fingerprint, "ok", None).unwrap();
    }
    let said = run(&root, &["--unanswered"]).stdout;
    let lines: Vec<&str> = said.lines().collect();
    assert!(lines[0].starts_with("record-owed: "), "{said}");
    // the second line, which a refusal's row keeps (its first three lines), names the file the runner reads
    assert!(
        lines[1].starts_with(&format!("{AT_DEVELOP}: {NOTES} (")),
        "{said}"
    );
    assert!(
        said.contains(&format!("quote-check:0094#k  - the note's link changed (READABLE on the page it now opens) - {AT_DEVELOP}")),
        "{said}"
    );
    // no develop: nothing said of it
    git(&root, &["update-ref", "-d", DEVELOP]);
    assert!(!run(&root, &["--unanswered"]).stdout.contains(AT_DEVELOP));
}
