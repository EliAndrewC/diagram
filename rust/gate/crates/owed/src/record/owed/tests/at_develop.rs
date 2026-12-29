// A unit answered only at `develop`'s content: the lane's batch holds an older version of the unit's text, so its answer does not
// count there though one stands. `--unanswered` gives, on its second line, the words the lane reads and the files that differ, and
// marks the unit, so that the refusal says why.

use std::path::Path;

use karo_gate_core::record::AT_DEVELOP;

use super::{git, held, put, run, store, units, write_answer};
use crate::record::testkit::NOTES;

const DEVELOP: &str = "refs/heads/develop";

// `--unanswered` as the lane's batch asks it, a landing's empty base handed to it.
fn unanswered(root: &Path) -> String {
    karo_gate_core::delta_base::with("", || run(root, &["--unanswered"]).stdout)
}

// The note `k` with the link `href`: the quote-check unit on it owed against the base's.
fn note(href: &str) -> String {
    format!("<ol>\n<li data-note=\"k\">\"a passage\" <a href=\"{href}\"><code>key-a</code></a></li>\n<li data-note=\"t\">\"the hedge\" \u{300c}\u{57a3}\u{6839}\u{300d} (translated)<span class=\"orig\" data-orig=\"o1\"></span></li>\n<li data-note=\"z\">no publicly readable source</li>\n</ol>\n")
}

// The record with HEAD holding the note at `e.org/b` (the batch's older content) and `develop` one commit on, at `e.org/c`; the
// base's commit.
fn frozen_before(tag: &str) -> (crate::checks::TempDir, String) {
    let root = held(tag);
    let base = git(&root, &["rev-parse", "HEAD"]);
    put(&root, NOTES, &note("https://e.org/b"));
    super::commit_all(&root, "the batch's content");
    git(&root, &["checkout", "-q", "-b", "develop"]);
    put(&root, NOTES, &note("https://e.org/c"));
    super::commit_all(&root, "develop's fix");
    git(&root, &["checkout", "-q", "-"]);
    (root, base)
}

// Asserts RECORD_CHECKS_OWED_BY_WORDS.answered_elsewhere_named.
#[test]
fn a_unit_answered_only_at_develop_s_content_is_said_so_naming_the_file() {
    let (root, base) = frozen_before("owed-at-develop");
    let before = unanswered(&root);
    assert!(before.contains("quote-check:0094#k"), "{before}");
    assert!(!before.contains(AT_DEVELOP), "{before}");
    // every unit answered at develop's content
    let s = store(&root);
    let theirs = units(&root, Some(&base), Some(DEVELOP), &["record"], "").unwrap();
    for u in &theirs {
        write_answer(&s, &u.slug, &u.fingerprint, "ok", None).unwrap();
    }
    let said = unanswered(&root);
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
    // answered at the same words here and there, but at develop's link alone
    for u in &theirs {
        let pair = u.links.as_deref().unwrap_or("");
        super::super::answers::keep_reading(&s, &u.slug, pair, "links").unwrap();
    }
    assert!(unanswered(&root).contains(AT_DEVELOP));
    // no develop: nothing said of it
    git(&root, &["update-ref", "-d", DEVELOP]);
    assert!(!unanswered(&root).contains(AT_DEVELOP));
}
