// The check's self-test, over a record of its own: its rows name question files, and retired forms, that are not the record's.

use karo_gate_tree::checks::scratch;

use super::super::Outcome;
use super::{exempt, line_problems, Forms, Mapping, MAPPING};

// A self-test row: (the line, fixture, refusal data, landed spec, what the first finding must contain, or "" for none).
pub(super) type Row = (&'static str, bool, bool, bool, &'static str);

pub(super) const SELFTEST: &[Row] = &[
    ("see research/questions/0412-reservoir-ponds-tameike.html, research/contents.json#water and research/sources/ and research/site/", false, false, false, ""),
    ("built as research/site/q/x.html.", false, false, false, "`research/site/q/x.html` - a page of the built site"),
    ("research/site/all.html", false, false, false, "a page of the built site"),
    ("research/site/q/<heading id>.html, /r/research/site/q/x.html", false, false, false, ""),
    ("research/site/q/x.html", true, false, false, ""),
    ("research/sources/010-works-cited/00000/0010-a.html", false, false, false, "no such source file"),
    ("research/questions/0499-gone.html", false, false, false, "no such question file"),
    ("it was research/questions/0499-gone.html.", false, false, false, "`research/questions/0499-gone.html` - no such question file"),
    ("see research/questions/0412-reservoir-ponds-tameike.html. Then research/questions/0499-gone.html.bak", false, false, false, ""),
    ("research/questions/gone.html", false, false, false, "`research/questions/gone.html` - no such question file"),
    ("research/questions/{page}.html, research/questions/NNNN-<slug>.html and research/questions/*.html", false, false, false, ""),
    ("it was research/water/120-reservoir-ponds-tameike.html.", false, false, false, "it is now `research/questions/0412-reservoir-ponds-tameike.html`"),
    ("kept in research/water/.", false, false, false, "name research/contents.json#water"),
    ("kept in research/sources/.", false, false, false, ""),
    ("research/contents.json#nowhere", false, false, false, "no such section"),
    ("research/water/120-reservoir-ponds-tameike.html", false, false, false, "it is now `research/questions/0412-reservoir-ponds-tameike.html`"),
    ("research/towns/030-gone.html", false, false, false, "name its question"),
    ("research/water/ and", false, false, false, "name research/contents.json#water"),
    ("research/rendering/water/", false, false, false, "name research/contents.json#water"),
    ("research/water.html#x", false, false, false, "a built page; name research/contents.json#water"),
    ("research/SOURCES.html", false, false, false, "research/sources/"),
    ("water 120 and water/120", false, false, false, "it is now 0412"),
    ("water 015", false, false, false, "now 0413"),
    ("water 121, water 120-130, 120 water", false, false, false, ""),
    ("water 120.5 monme", false, false, false, ""),
    ("make check-bundle PAGE=water SECTION=120", false, false, false, "name `Q=0412`"),
    ("make record-prepass PAGE=water", false, false, false, "name `IN=water`"),
    ("PAGE=water SECTION=121", false, false, true, ""),
    ("PAGE=water SECTION=121", false, false, false, "name `Q=<NNNN>`"),
    (concat!("see research/water", ".md for it"), false, false, false, "name research/contents.json#water"),
    ("research/contents.json#water*.html", false, false, false, "glued after a section id"),
    ("<code>research/contents.json#water</code>", false, false, false, ""),
    ("research/contents.json#water<NNN>-<id>.html", false, false, false, "glued after a section id"),
    ("research/contents.json#water.", false, false, false, ""),
    ("glob(REPO / \"research/water\")", false, false, false, "name research/contents.json#water"),
    ("research/questions/0499-made-up.html", true, false, false, ""),
    ("research/water/120-reservoir-ponds-tameike.html", true, false, false, "it is now"),
    ("research/water/120-reservoir-ponds-tameike.html", false, true, false, ""),
    (concat!("specs", "/229-rule-files-into-research/audit/x.md"), false, false, false, ""),
    // a directory named research below another is no pointer into the record: only a path from the repository's root is
    ("the crate rust/gate/crates/research/src/ and https://example.org/papers/research/water/", false, false, false, ""),
    // a worktree is a root too: a pointer written from one is still read
    ("/diagram/.worktrees/x/research/water/", false, false, false, "name research/contents.json#water"),
    ("/diagram/research/questions/0499-gone.html", false, false, false, "no such question file"),
    ("../../research/water/", false, false, false, "name research/contents.json#water"),
    ("$R/research/water/", false, false, false, "name research/contents.json#water"),
    ("https://github.com/EliAndrewC/diagram/blob/main/research/water/", false, false, false, "name research/contents.json#water"),
];

pub(super) fn own_record() -> (Forms, Mapping) {
    let record = scratch("research-pointers");
    let _ = std::fs::create_dir_all(record.join("questions"));
    let _ = std::fs::write(
        record.join("questions/0412-reservoir-ponds-tameike.html"),
        "x",
    );
    let _ = std::fs::write(
        record.join("contents.json"),
        r#"{"sections": [{"id": "countryside", "sections": [{"id": "water"}]}]}"#,
    );
    let _ = std::fs::write(
        record.join(MAPPING),
        r#"{"files": {"water/120-reservoir-ponds-tameike.html": "questions/0412-reservoir-ponds-tameike.html"}, "pages": {"water": "water"}, "numbers": {"water 120": "0412", "rendering/water 015": "0413"}}"#,
    );
    let built = (Forms::new(), Mapping::new(&record));
    let _ = std::fs::remove_dir_all(&record);
    built
}

// The rows whose verdict is not what they say.
pub(super) fn wrong_rows<'a>(rows: &'a [Row], forms: &Forms, mapping: &Mapping) -> Vec<&'a str> {
    rows.iter()
        .filter(|(line, fixture, data, landed, want)| {
            let found = line_problems(forms, line, mapping, *fixture, *data, *landed);
            if want.is_empty() {
                !found.is_empty()
            } else {
                !found.first().is_some_and(|f| f.contains(want))
            }
        })
        .map(|(line, ..)| *line)
        .collect()
}

// Prove the check still bites, over a record of its own.
pub(super) fn selftest() -> Outcome {
    let (forms, mapping) = own_record();
    let wrong = wrong_rows(SELFTEST, &forms, &mapping);
    let exempt_right = exempt(concat!("specs", "/180-x/request.md"))
        && exempt(concat!("specs", "/483-x/request/01-x.md"))
        && exempt("research/moved-303.json")
        && !exempt("CLAUDE.md")
        && !exempt("research/CLAUDE.md")
        && exempt("tests/hooks/fixtures/x.json")
        && !exempt("tests/x.py")
        && !exempt("scripts/x.py");
    Outcome::selftest(
        wrong.is_empty() && exempt_right,
        "check-research-pointers selftest ok\n",
        format!("check-research-pointers SELFTEST FAILED: {wrong:?}\n"),
    )
}
