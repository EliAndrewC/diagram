// A viewer's page: the picture kept in its place, and what is said where there is none.

use std::sync::Arc;

use serde_json::{json, Map};

use super::{capture, earlier_text, is_viewer, kept_pictures, passed_for_copy, picture_of, Kept};
use crate::capture::Held;
use crate::fetch::{Client, Fetched};
use crate::manifest::{archive_url, owed, read_row, settle, write_row};
use crate::testkit::{Fake, World};
use l7r_gate_research::record::archive::Cited;

const PAGE: &str = "https://dl.ndl.go.jp/pid/1020188/1/317";
const PICTURE: &str = "https://dl.ndl.go.jp/api/iiif/1020188/R0000317/full/2400,/0/default.jpg";
const WORK: &str = "https://dl.ndl.go.jp/pid/1020188";
const JPEG: &[u8] = b"\xff\xd8page\xff\xd9";

// A browser on which every viewer renders whole, as the real ones do.
fn viewers(urls: &[&str]) -> Fake {
    let mut fake = Fake::default();
    for url in urls {
        fake.serve(url, 200, "text/html", b"<p>viewer</p>");
        fake.renders
            .insert((*url).to_owned(), ("M".into(), "title and buttons".into()));
    }
    fake
}

#[test]
fn an_address_is_known_for_a_viewer_and_leads_to_the_picture_of_its_one_page() {
    assert_eq!(picture_of(PAGE).as_deref(), Some(PICTURE));
    assert_eq!(
        picture_of(&format!("{PAGE}/?x=1")).as_deref(),
        Some(PICTURE)
    );
    for no_page in [
        WORK,
        "https://dl.ndl.go.jp/pid/1020188/1/0",
        "https://dl.ndl.go.jp/pid/1020188/2/5",
        "https://dl.ndl.go.jp/info:ndljp/pid/1020188/5",
        "https://archive.org/details/b22289379/page/n3",
        "https://www.archive.org/details/b22289379",
    ] {
        assert!(is_viewer(no_page), "{no_page}");
        assert_eq!(picture_of(no_page), None, "{no_page}");
    }
    for other in [
        PICTURE,
        "https://archive.org/stream/a/a_djvu.txt",
        "https://e.org/pid/1/1/1",
    ] {
        assert!(!is_viewer(other), "{other}");
    }
}

#[test]
fn a_cited_page_is_kept_as_its_picture_with_the_viewers_text() {
    let w = World::new("viewer-page");
    let r = w.research();
    let mut fake = viewers(&[PAGE]);
    fake.serve(PICTURE, 200, "image/jpeg", JPEG);
    let got = capture(&mut fake, PAGE, &Held::default(), "", &r).unwrap();
    assert_eq!(got.outcome, "archived");
    assert_eq!(
        got.files,
        vec![
            ("served.jpg".to_owned(), JPEG.to_vec()),
            ("text.txt".to_owned(), b"title and buttons".to_vec())
        ]
    );
    assert_eq!(got.record["url"], PAGE);
    assert_eq!(got.record["final_url"], PICTURE);
    assert_eq!(got.record["origin"], "live");
    // with the text of an earlier capture the viewer itself is not asked
    fake.asked.clear();
    let again = capture(&mut fake, PAGE, &Held::default(), "had", &r).unwrap();
    assert_eq!(again.files[1].1, b"had");
    assert_eq!(fake.asked, [format!("get {PICTURE}")]);
}

#[test]
fn a_viewer_without_its_picture_is_no_copy() {
    let w = World::new("viewer-none");
    let r = w.research();
    let details = "https://archive.org/details/b22289379";
    let mut fake = viewers(&[PAGE, WORK, details]);
    for url in [WORK, details] {
        let got = capture(&mut fake, url, &Held::default(), "", &r).unwrap();
        assert_eq!(got.outcome, "partial", "{url}");
        assert_eq!(
            got.reason,
            "a viewer, not the page it shows: its address names no one page"
        );
        assert_eq!(got.record["whole_page"], false);
    }
    fake.serve(PICTURE, 403, "text/html", b"no");
    let refused = capture(&mut fake, PAGE, &Held::default(), "", &r).unwrap();
    assert_eq!(refused.outcome, "partial");
    assert!(refused
        .reason
        .ends_with("its picture could not be had, HTTP 403"));
    fake.serve(PICTURE, 200, "application/json", b"{}");
    let other = capture(&mut fake, PAGE, &Held::default(), "", &r).unwrap();
    assert!(other
        .reason
        .ends_with("its picture came as application/json"));
    let gm_copy = Held {
        gm_copy: true,
        ..Held::default()
    };
    let gm = capture(&mut fake, WORK, &gm_copy, "", &r).unwrap();
    assert_eq!(gm.outcome, "archived-gm-copy");
    // a page that is no viewer's is captured as before, and so is a viewer that is gone
    let mut plain = viewers(&["https://e.org/a"]);
    let page = capture(&mut plain, "https://e.org/a", &Held::default(), "", &r).unwrap();
    assert_eq!(
        (page.outcome.as_str(), page.reason.as_str()),
        ("archived", "")
    );
    let gone = capture(&mut plain, WORK, &Held::default(), "", &r).unwrap();
    assert_eq!(gone.outcome, "unreachable");
}

#[test]
fn a_row_that_calls_a_viewer_a_copy_is_owed_until_the_picture_is_in() {
    let w = World::new("viewer-owed");
    l7r_gate_research::fixture::put(
        &w.research(),
        "sources/010-works-cited/00000/0900-viewer.html",
        &format!("<h3 id=\"viewer\">V</h3>\n<p>{PAGE} {WORK}</p>\n"),
    );
    let waiting = |w: &World| {
        let all = owed(&w.root).unwrap().into_iter().map(|(u, _)| u);
        all.filter(|u| is_viewer(u)).collect::<Vec<_>>()
    };
    let store = w.store();
    let old = "ab/old/20260101T000000Z";
    let wc = store.dir.join(old);
    std::fs::create_dir_all(&wc).unwrap();
    std::fs::write(wc.join("text.txt"), "the old title").unwrap();
    let row_of = |url: &str| json!({"url": url, "outcome": "archived", "final_url": url, "path": old, "first": old, "captured": "2026-12-22T00:00:00+00:00"});
    let mut fake = viewers(&[WORK]);
    fake.serve(PICTURE, 200, "image/jpeg", JPEG);
    let who = Cited::default();
    for url in [PAGE, WORK] {
        assert!(passed_for_copy(url, &row_of(url)));
        write_row(&w.root, url, &row_of(url)).unwrap();
    }
    assert_eq!(waiting(&w).len(), 2);
    for url in [PAGE, WORK] {
        archive_url(&w.root, url, &who, &mut fake, &store, false).unwrap();
    }
    assert_eq!(settle(&w.root).unwrap(), 2);
    assert_eq!(waiting(&w), Vec::<String>::new());
    let row = read_row(&w.root, PAGE).unwrap();
    assert_eq!(row["outcome"], "archived");
    assert_eq!(row["first"], old);
    assert_eq!(earlier_text(PAGE, &row, &store.dir), "the old title");
    assert_eq!(earlier_text("https://e.org/a", &row, &store.dir), "");
    assert_eq!(earlier_text(PAGE, &Map::new(), &store.dir), "");
    assert_eq!(read_row(&w.root, WORK).unwrap()["outcome"], "partial");
    assert!(!passed_for_copy("https://e.org/a", &row_of(PAGE)));
    // the picture stands when the library fails later
    let mut down = viewers(&[PAGE]);
    archive_url(&w.root, PAGE, &who, &mut down, &store, false).unwrap();
    settle(&w.root).unwrap();
    assert_eq!(read_row(&w.root, PAGE).unwrap(), row);
}

#[test]
fn a_kept_download_stands_for_the_picture_and_says_so() {
    let w = World::new("viewer-kept");
    let file = w.dir.path().join("kept.jpg");
    std::fs::write(&file, JPEG).unwrap();
    let table = w.dir.path().join("kept.tsv");
    let bare = PAGE.trim_start_matches("https://");
    std::fs::write(&table, format!("{bare}\t{}\n", file.display())).unwrap();
    let pictures = kept_pictures(&table).unwrap();
    let mut kept = Kept {
        inner: Box::new(viewers(&[PAGE])),
        pictures: Arc::clone(&pictures),
    };
    let got = capture(&mut kept, PAGE, &Held::default(), "", &w.research()).unwrap();
    assert_eq!(got.outcome, "archived");
    assert_eq!(got.files[0].1, JPEG);
    assert_eq!(got.files[1].1, b"title and buttons");
    assert_eq!(got.record["origin"], "a kept download, kept.jpg");
    assert_eq!(got.record["final_url"], PICTURE);
    // a file gone since the table was read: the site is asked
    std::fs::remove_file(&file).unwrap();
    assert!(!kept.get(PICTURE).error.is_empty());
    // refused: a picture cut short, a work, a line with no file, no table
    std::fs::write(&file, b"\xff\xd8cut").unwrap();
    assert_eq!(kept_pictures(&table).unwrap_err().kind, "ValueError");
    std::fs::write(&file, JPEG).unwrap();
    for line in [format!("{WORK}\t{}", file.display()), PAGE.to_owned()] {
        std::fs::write(&table, line).unwrap();
        assert_eq!(kept_pictures(&table).unwrap_err().kind, "ValueError");
    }
    assert_eq!(kept_pictures(w.dir.path()).unwrap_err().kind, "OSError");
}

#[test]
fn a_sessions_file_stands_for_the_page_a_viewer_does_not_give() {
    let w = World::new("viewer-file");
    let file = Fetched {
        url: WORK.to_owned(),
        status: Some(200),
        content_type: "image/jpeg".to_owned(),
        body: JPEG.to_vec(),
        ..Fetched::default()
    };
    let mut fake = viewers(&[WORK]);
    let mut take = |file: &Fetched| {
        let held = Held {
            file: Some(file),
            ..Held::default()
        };
        capture(&mut fake, WORK, &held, "", &w.research()).unwrap()
    };
    let got = take(&file);
    assert_eq!(got.outcome, "archived");
    assert_eq!(got.files, vec![("served.jpg".to_owned(), JPEG.to_vec())]);
    let row = json!({"outcome": got.outcome, "final_url": got.record["final_url"]});
    assert!(!passed_for_copy(WORK, &row));
    // a saved copy of the viewer itself is no page
    let html = Fetched {
        content_type: "text/html".to_owned(),
        ..file
    };
    assert_eq!(take(&html).outcome, "partial");
}
