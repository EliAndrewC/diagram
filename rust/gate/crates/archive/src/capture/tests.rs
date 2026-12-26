// One capture: the outcome, the files and the record of each way a page can answer.

use serde_json::json;

use super::{
    capture, files_of, from_snapshot, merged, record_of, split_large, with, Held, SERVED_KEPT,
};
use crate::fetch::{session_file, Fetched, BOT_WALL};
use crate::testkit::{Fake, World};

const WAY: &str = "https://archive.org/wayback/available?url=";

fn snapshot(fake: &mut Fake, url: &str, raw_status: i64) {
    let ask = format!(
        "{WAY}{}",
        l7r_gate_research::verbatim::fetch::quote(url, "")
    );
    let body = json!({"archived_snapshots": {"closest": {"available": true, "url": "http://web.archive.org/web/20200101000000/x", "timestamp": "20200101000000"}}});
    fake.serve(&ask, 200, "application/json", body.to_string().as_bytes());
    fake.serve(
        "https://web.archive.org/web/20200101000000id_/x",
        raw_status,
        "text/html",
        b"<p>old</p>",
    );
}

fn names(files: &[(String, Vec<u8>)]) -> Vec<&str> {
    files.iter().map(|(n, _)| n.as_str()).collect()
}

#[test]
fn a_live_page_is_archived_whole_or_partial() {
    let w = World::new("capture-live");
    let r = w.research();
    let mut fake = Fake::default();
    fake.serve(
        "http://h/p",
        200,
        "text/html",
        b"<html><script>{\"wgRevisionId\":7}</script></html>",
    );
    fake.renders
        .insert("http://h/p".into(), ("M".into(), "text".into()));
    let got = capture(&mut fake, "http://h/p", &Held::default(), &r).unwrap();
    assert_eq!(got.outcome, "archived");
    assert_eq!(names(&got.files), ["served.html", "page.mhtml", "text.txt"]);
    assert_eq!(got.record["revision"], "7");
    assert_eq!(got.record["whole_page"], true);
    fake.serve("http://h/q", 200, "text/html", b"<p>shown</p>");
    let partial = capture(&mut fake, "http://h/q", &Held::default(), &r).unwrap();
    assert_eq!(partial.outcome, "partial");
    assert_eq!(
        partial.reason,
        "the page would not render whole: its served HTML and text are kept"
    );
    assert_eq!(names(&partial.files), ["served.html", "text.txt"]);
}

#[test]
fn a_dead_page_takes_a_snapshot_then_the_gms_copy_else_is_unreachable() {
    let w = World::new("capture-dead");
    let r = w.research();
    let mut fake = Fake::default();
    snapshot(&mut fake, "http://h/snap", 200);
    // a snapshot whose render shows no text keeps the text of the page as served
    fake.renders.insert(
        "https://web.archive.org/web/20200101000000/x".into(),
        ("M".into(), String::new()),
    );
    let snap = capture(
        &mut fake,
        "http://h/snap",
        &Held {
            gm_copy: true,
            cache_text: "cached",
            ..Held::default()
        },
        &r,
    )
    .unwrap();
    assert_eq!(snap.outcome, "archived-earlier-snapshot");
    assert_eq!(snap.record["origin"], "wayback 20200101000000");
    assert_eq!(
        snap.record["live_failure"],
        "APIRequestContext.get: connect ECONNREFUSED"
    );
    assert_eq!(
        names(&snap.files),
        ["served.html", "page.mhtml", "text.txt"]
    );
    assert_eq!(snap.files[2].1, b"old");
    let gm = capture(
        &mut fake,
        "http://h/nosnap",
        &Held {
            gm_copy: true,
            cache_text: "cached",
            ..Held::default()
        },
        &r,
    )
    .unwrap();
    assert_eq!(gm.outcome, "archived-gm-copy");
    assert!(gm.files.is_empty());
    assert_eq!(gm.record, json!({"url": "http://h/nosnap", "live_failure": "APIRequestContext.get: connect ECONNREFUSED", "origin": "the GM's downloaded copy"}).as_object().unwrap().clone());
    let none = capture(
        &mut fake,
        "http://h/nosnap",
        &Held {
            cache_text: "cached",
            ..Held::default()
        },
        &r,
    )
    .unwrap();
    assert_eq!(
        (none.outcome.as_str(), names(&none.files)),
        ("unreachable", vec!["page-cache-text.txt"])
    );
    assert!(capture(&mut fake, "http://h/nosnap", &Held::default(), &r)
        .unwrap()
        .files
        .is_empty());
    // a snapshot that will not fetch counts as none
    snapshot(&mut fake, "http://h/snapdown", 404);
    assert_eq!(
        capture(&mut fake, "http://h/snapdown", &Held::default(), &r)
            .unwrap()
            .outcome,
        "unreachable"
    );
    assert!(from_snapshot(&mut fake, "http://h/unasked", "why", &r)
        .unwrap()
        .is_none());
    // a snapshot whose render shows text keeps that text
    snapshot(&mut fake, "http://h/snap", 200);
    fake.renders.insert(
        "https://web.archive.org/web/20200101000000/x".into(),
        ("M".into(), "rendered old".into()),
    );
    let shown = from_snapshot(&mut fake, "http://h/snap", "why", &r)
        .unwrap()
        .unwrap();
    assert_eq!(shown.files[2].1, b"rendered old");
    // a snapshot that is no web page is not rendered
    fake.serve(
        "https://web.archive.org/web/20200101000000id_/x",
        200,
        "application/pdf",
        crate::testkit::PDF,
    );
    let pdf = from_snapshot(&mut fake, "http://h/snap", "why", &r)
        .unwrap()
        .unwrap();
    assert_eq!(names(&pdf.files), ["served.pdf", "text.txt"]);
}

#[test]
fn a_refused_page_takes_the_gms_copy_then_a_snapshot_then_the_held_text() {
    let w = World::new("capture-refused");
    let r = w.research();
    let mut fake = Fake::default();
    fake.serve("http://h/wall", 403, "text/html", b"<p>no bots</p>");
    let gm = capture(
        &mut fake,
        "http://h/wall",
        &Held {
            gm_copy: true,
            ..Held::default()
        },
        &r,
    )
    .unwrap();
    assert_eq!(gm.outcome, "archived-gm-copy");
    assert_eq!(gm.record["origin"], "the GM's downloaded copy");
    assert_eq!(gm.record["status"], 403);
    // the refusal the site served is no copy of the page
    assert!(gm.files.is_empty());
    snapshot(&mut fake, "http://h/wall", 200);
    assert_eq!(
        capture(&mut fake, "http://h/wall", &Held::default(), &r)
            .unwrap()
            .outcome,
        "archived-earlier-snapshot"
    );
    fake.serve("http://h/wall2", 403, "text/html", b"<p>no bots</p>");
    let partial = capture(
        &mut fake,
        "http://h/wall2",
        &Held {
            cache_text: "cached",
            ..Held::default()
        },
        &r,
    )
    .unwrap();
    assert_eq!(
        (partial.outcome.as_str(), names(&partial.files)),
        ("partial", vec!["page-cache-text.txt"])
    );
    assert_eq!(partial.reason, "HTTP 403: the page cache's text is kept");
    let nothing = capture(&mut fake, "http://h/wall2", &Held::default(), &r).unwrap();
    assert_eq!(
        (
            nothing.outcome.as_str(),
            nothing.reason.as_str(),
            nothing.files.len()
        ),
        ("unreachable", "HTTP 403", 0)
    );
    // a page that came and showed no text is the source's own, and is kept
    fake.serve("http://h/blank", 200, "text/html", b"<script></script>");
    fake.renders
        .insert("http://h/blank".into(), ("M".into(), String::new()));
    let blank = capture(&mut fake, "http://h/blank", &Held::default(), &r).unwrap();
    assert_eq!(
        (
            blank.outcome.as_str(),
            blank.reason.as_str(),
            names(&blank.files)
        ),
        (
            "partial",
            "the page showed no text",
            vec!["served.html", "page.mhtml"]
        )
    );
    assert_eq!(
        capture(&mut fake, "https://grokipedia.com/x", &Held::default(), &r)
            .unwrap_err()
            .kind,
        "Blocked"
    );
}

// A site's bot check, served with status 200, is no copy: not the live one, not a snapshot of one, not the page cache's text of one.
#[test]
fn a_bot_check_is_never_kept_as_the_page() {
    const WALL: &str = "Checking your browser\nThis will only take a few seconds...";
    let w = World::new("capture-bot-check");
    let r = w.research();
    let mut fake = Fake::default();
    let url = "http://h/walled";
    fake.serve(url, 200, "text/html", b"<p>Robot or human?</p>");
    fake.renders
        .insert(url.into(), ("M".into(), WALL.to_owned()));
    let holding = |cache_text| Held {
        cache_text,
        ..Held::default()
    };
    let nothing = capture(&mut fake, url, &holding(WALL), &r).unwrap();
    assert_eq!(
        (
            nothing.outcome.as_str(),
            nothing.reason.as_str(),
            nothing.files.len()
        ),
        ("unreachable", BOT_WALL, 0)
    );
    let cached = capture(&mut fake, url, &holding("the page"), &r).unwrap();
    assert_eq!(
        (cached.outcome.as_str(), names(&cached.files)),
        ("partial", vec!["page-cache-text.txt"])
    );
    // the site served the page, and only the browser's view of it was walled: the bytes are kept, the view is not
    let half = "http://h/half";
    fake.serve(half, 200, "text/html", b"<p>the article</p>");
    fake.renders
        .insert(half.into(), ("M".into(), WALL.to_owned()));
    let served = capture(&mut fake, half, &holding("as read before"), &r).unwrap();
    assert_eq!(
        (served.outcome.as_str(), served.reason.as_str()),
        ("partial", SERVED_KEPT)
    );
    assert_eq!(
        names(&served.files),
        ["served.html", "text.txt", "page-cache-text.txt"]
    );
    assert_eq!(served.files[1].1, b"the article");
    snapshot(&mut fake, url, 200);
    // the archive's view is its offline notice: the snapshot's own bytes are kept, and the notice is not
    const OFFLINE: &str =
        "Temporarily Offline\n\nInternet Archive services are temporarily offline.";
    let view = "https://web.archive.org/web/20200101000000/x";
    let raw = "https://web.archive.org/web/20200101000000id_/x";
    fake.renders
        .insert(view.into(), ("notice".into(), OFFLINE.to_owned()));
    let kept = from_snapshot(&mut fake, url, "why", &r).unwrap().unwrap();
    assert_eq!(names(&kept.files), ["served.html", "text.txt"]);
    assert_eq!(kept.files[1].1, b"old");
    // a snapshot taken of the wall itself is none
    fake.serve(raw, 200, "text/html", b"<p>Robot or human?</p>");
    fake.renders
        .insert(raw.into(), ("M".into(), WALL.to_owned()));
    assert!(from_snapshot(&mut fake, url, "why", &r).unwrap().is_none());
    fake.renders
        .insert(view.into(), ("M".into(), "the page".to_owned()));
    let old = capture(&mut fake, url, &Held::default(), &r).unwrap();
    assert_eq!(old.outcome, "archived-earlier-snapshot");
    assert_eq!(old.record["live_failure"], BOT_WALL);
}

// The Wayback Machine's own refusal is no copy: its snapshot is kept by the page it rendered, and by nothing else.
#[test]
fn a_snapshot_the_wayback_machine_refused_is_kept_only_as_it_rendered() {
    let w = World::new("capture-snapshot-refused");
    let r = w.research();
    let mut fake = Fake::default();
    snapshot(&mut fake, "http://h/busy", 429);
    assert_eq!(
        from_snapshot(&mut fake, "http://h/busy", "why", &r),
        Ok(None)
    );
    for said in [
        "Too Many Requests\nslow down",
        "429 Too Many",
        "HTTP Error 503",
    ] {
        fake.renders.insert(
            "https://web.archive.org/web/20200101000000/x".into(),
            ("M".into(), said.into()),
        );
        let got = from_snapshot(&mut fake, "http://h/busy", "why", &r);
        assert_eq!(got, Ok(None), "{said}");
    }
    fake.renders.insert(
        "https://web.archive.org/web/20200101000000/x".into(),
        ("M".into(), "rendered old".into()),
    );
    let got = from_snapshot(&mut fake, "http://h/busy", "why", &r)
        .unwrap()
        .unwrap();
    assert_eq!(names(&got.files), ["page.mhtml", "text.txt"]);
}

// A snapshot that shows no text, as archived or in the archive's own view, would be kept as a copy that holds nothing.
#[test]
fn a_snapshot_that_shows_no_text_is_none_unless_its_view_does() {
    let w = World::new("capture-snapshot-blank");
    let r = w.research();
    let mut fake = Fake::default();
    let url = "http://h/blank";
    let view = "https://web.archive.org/web/20200101000000/x";
    snapshot(&mut fake, url, 200);
    fake.serve(
        "https://web.archive.org/web/20200101000000id_/x",
        200,
        "text/html",
        b"<div id=app></div>",
    );
    assert_eq!(from_snapshot(&mut fake, url, "why", &r), Ok(None));
    fake.renders
        .insert(view.into(), ("M".into(), " \n".to_owned()));
    assert_eq!(from_snapshot(&mut fake, url, "why", &r), Ok(None));
    fake.renders
        .insert(view.into(), ("M".into(), "the page".to_owned()));
    let kept = from_snapshot(&mut fake, url, "why", &r).unwrap().unwrap();
    assert_eq!(
        names(&kept.files),
        ["served.html", "page.mhtml", "text.txt"]
    );
}

// What a session read of a page its site refuses is the copy kept, before a snapshot or the GM's; a page that is served is kept itself.
#[test]
fn a_session_s_file_stands_in_for_a_page_that_is_not_served() {
    let w = World::new("capture-file");
    let r = w.research();
    let mut fake = Fake::default();
    fake.serve("http://h/a.pdf", 406, "text/html", b"<h1>406</h1>");
    snapshot(&mut fake, "http://h/a.pdf", 200);
    let at = w.dir.path().join("a.pdf");
    std::fs::write(&at, crate::testkit::PDF).unwrap();
    let file = session_file("http://h/a.pdf", &at).unwrap();
    let held = Held {
        gm_copy: true,
        cache_text: "cached",
        file: Some(&file),
    };
    let got = capture(&mut fake, "http://h/a.pdf", &held, &r).unwrap();
    assert_eq!(
        (got.outcome.as_str(), names(&got.files)),
        ("archived", vec!["served.pdf", "text.txt"])
    );
    assert_eq!(
        got.reason,
        "HTTP 406: the file a session downloaded is kept"
    );
    assert_eq!(
        (&got.record["origin"], &got.record["live_failure"]),
        (&json!("a file a session downloaded"), &json!("HTTP 406"))
    );
    fake.serve(
        "http://h/a.pdf",
        200,
        "application/pdf",
        crate::testkit::PDF,
    );
    let live = capture(&mut fake, "http://h/a.pdf", &held, &r).unwrap();
    assert_eq!(live.record["origin"], "live");
}

#[test]
fn a_signed_link_is_recorded_without_its_signature() {
    let landed = |to: &str| {
        let got = Fetched {
            url: "http://h/a".into(),
            final_url: to.into(),
            ..Fetched::default()
        };
        record_of("http://h/a", &got, "live")["final_url"].clone()
    };
    assert_eq!(landed("http://s/x?a=1&X-Amz-Signature=f0"), "http://s/x");
    assert_eq!(landed("http://s/x?a=1"), "http://s/x?a=1");
}

#[test]
fn the_files_and_the_record_in_the_pythons_order_and_parts_past_the_limit() {
    let got = Fetched {
        url: "u".into(),
        status: None,
        content_type: "application/pdf".into(),
        body: b"%PDF".to_vec(),
        text: "t".into(),
        ..Fetched::default()
    };
    assert_eq!(names(&files_of(&got)), ["served.pdf", "text.txt"]);
    let rec = record_of("c", &got, "live");
    assert_eq!(
        rec.keys().collect::<Vec<_>>(),
        [
            "url",
            "fetched_url",
            "final_url",
            "status",
            "content_type",
            "sha256",
            "bytes",
            "revision",
            "origin",
            "whole_page"
        ]
    );
    assert_eq!(
        (
            rec["final_url"].clone(),
            rec["status"].clone(),
            rec["revision"].clone()
        ),
        (json!("u"), json!(null), json!(""))
    );
    let moved = with(rec, "url", json!("again"));
    assert_eq!(moved.keys().next().unwrap(), "url");
    let (out, parts) = split_large(vec![("a".into(), vec![1; 5]), ("b".into(), vec![2; 2])], 2);
    assert_eq!(names(&out), ["a.part1", "a.part2", "a.part3", "b"]);
    assert_eq!(parts["a"]["parts"], 3);
    assert_eq!(parts["a"]["bytes"], 5);
    assert_eq!(
        names(&merged(
            vec![("x".into(), vec![1])],
            vec![("x".into(), vec![2]), ("y".into(), vec![])]
        )),
        ["x", "y"]
    );
}
