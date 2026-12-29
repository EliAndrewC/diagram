// The GM's notes as a citation's page.

use std::collections::HashMap;

use serde_json::{json, Map, Value};

use super::{local_path, note_links, plain, point_at_notes, read, section, slug};
use crate::sources::Entry;

fn entry(cite: &str) -> Entry {
    Entry {
        cite: cite.to_owned(),
        line: String::new(),
        what: String::new(),
        why: String::new(),
        used: String::new(),
    }
}

#[test]
fn a_notes_url_is_its_path_under_the_mount() {
    assert_eq!(
        local_path("https://github.com/EliAndrewC/l7r/blob/master/setting/budgets.md#town"),
        Some(("setting/budgets.md".to_owned(), "town".to_owned()))
    );
    assert_eq!(
        local_path("https://github.com/EliAndrewC/gm-assistant/blob/main/setting/castes.md"),
        Some(("gm-assistant/setting/castes.md".to_owned(), String::new()))
    );
    assert_eq!(local_path("https://e.org/a"), None);
    assert_eq!(local_path("../SOURCES.html#l7r-budgets"), None);
}

#[test]
fn a_heading_is_slugged_as_github_slugs_it() {
    assert_eq!(
        slug("Why so many high ranks - and why county magistrate is the median"),
        "why-so-many-high-ranks---and-why-county-magistrate-is-the-median"
    );
    assert_eq!(
        slug("What is a village, and who lives there?"),
        "what-is-a-village-and-who-lives-there"
    );
    assert_eq!(
        slug("Kazuma's **discretionary** `breakdown`"),
        "kazumas-discretionary-breakdown"
    );
    assert_eq!(plain("a [link](http://x) and *b* `c`"), "a link and b c");
}

#[test]
fn a_section_runs_to_the_next_heading_of_its_level() {
    let md = "# A\n\ntop\n\n## B\n\nb text\n\n### B1\n\nsub\n\n```\n# not a heading\n```\n\n## B\n\nsecond\n\n# C\n\nc text";
    assert_eq!(
        section(md, "b").unwrap(),
        "## B\n\nb text\n\n### B1\n\nsub\n\n```\n# not a heading\n```\n"
    );
    assert_eq!(section(md, "b-1").unwrap(), "## B\n\nsecond\n");
    assert_eq!(section(md, "c").unwrap(), "# C\n\nc text");
    assert_eq!(section(md, "not-a-heading"), None);
    assert_eq!(section(md, "nowhere"), None);
}

#[test]
fn a_notes_page_is_read_from_the_mount() {
    let d = karo_os::tempdir::TempDir::new("canon-read");
    std::fs::create_dir_all(d.join("setting")).unwrap();
    std::fs::write(
        d.join("setting/l7r.md"),
        "# A\n\nthe *x* here\n\n# B\n\nplain\n",
    )
    .unwrap();
    let url = "https://github.com/EliAndrewC/l7r/blob/master/setting/l7r.md";
    let got = read(&d, &format!("{url}#a")).unwrap();
    assert_eq!((got.state.as_str(), got.live), ("FETCHED", true));
    assert_eq!(got.text, "# A\n\nthe *x* here\n\n\n# A\n\nthe x here\n");
    assert_eq!(read(&d, &format!("{url}#b")).unwrap().text, "# B\n\nplain");
    assert!(read(&d, url).unwrap().text.contains("plain"));
    let missing = read(&d, &format!("{url}#zzz")).unwrap();
    assert_eq!(missing.state, "NOT-CHECKED");
    assert!(missing.why.contains("no heading #zzz"), "{}", missing.why);
    let gone = read(&d.join("nowhere"), url).unwrap();
    assert!(gone.why.contains("the GM's notes are not mounted here"));
    assert!(read(&d, "https://e.org/a").is_none());
}

#[test]
fn only_canon_keys_are_pointed_at_the_notes() {
    let u = "https://github.com/EliAndrewC/l7r/blob/master/setting/l7r.md#a";
    let entries = vec![
        (
            "l7r-notes".to_owned(),
            entry(&format!(
                "notes \"A\" ({u}), again ({u}) and https://github.com/x/l7r.md"
            )),
        ),
        ("l7r-budgets".to_owned(), entry("no url")),
        ("other".to_owned(), entry(&format!("({u})"))),
    ];
    let links = note_links(&entries);
    assert_eq!(
        links,
        HashMap::from([("l7r-notes".to_owned(), vec![u.to_owned()])])
    );
    let note = |key: &str, class: &str| -> Map<String, Value> {
        json!({"key": key, "class": class, "links": ["../SOURCES.html#k"]})
            .as_object()
            .unwrap()
            .clone()
    };
    let mut notes = vec![
        note("l7r-notes", "citation"),
        note("l7r-notes", "absence"),
        note("other", "citation"),
    ];
    point_at_notes(&mut notes, &links);
    assert_eq!(notes[0]["links"], json!([u]));
    assert_eq!(notes[1]["links"], json!(["../SOURCES.html#k"]));
    assert_eq!(notes[2]["links"], json!(["../SOURCES.html#k"]));
}
