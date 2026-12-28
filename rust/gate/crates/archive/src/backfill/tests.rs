// The backfill and its lanes.

use std::sync::Mutex;

use super::{backfill, lane, lanes, Lane};
use crate::fetch::Client;
use crate::manifest::{owed, read_row};
use crate::testkit::{Fake, World};
use crate::Error;

#[test]
fn every_url_of_a_host_is_in_one_lane() {
    let urls: Vec<String> = [
        "http://a/1",
        "http://b/1",
        "http://a/2",
        "http://c/1",
        "http://a/3",
        "http://b/2",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    assert_eq!(
        lanes(&urls, 2),
        vec![
            vec!["http://a/1", "http://a/2", "http://a/3"],
            vec!["http://b/1", "http://b/2", "http://c/1"]
        ]
    );
    assert_eq!(lanes(&urls, 0).len(), 1);
    assert_eq!(lanes(&urls, 9).len(), 3);
}

// Asserts CITED_PAGES_ARCHIVED.every_page.
#[test]
fn a_lane_archives_its_urls_recycles_its_browser_and_pushes_past_the_limit() {
    let w = World::new("backfill-lane");
    let store = w.store();
    let said = Mutex::new(Vec::new());
    let starts = Mutex::new(0);
    let start = |_: &std::path::Path| -> crate::Result<Box<dyn Client>> {
        *starts.lock().unwrap() += 1;
        Ok(Box::new(Fake::default()))
    };
    let say = |l: &str| said.lock().unwrap().push(l.to_owned());
    let urls: Vec<String> = (0..=super::RECYCLE_EVERY)
        .map(|n| format!("https://e.org/n{n}"))
        .collect();
    let who = vec![(
        "https://e.org/n1".to_owned(),
        l7r_gate_research::record::archive::Cited {
            keys: vec!["src-a".into()],
            notes: vec![],
        },
    )];
    std::fs::write(w.home.join("source-archive.unpushed"), "999999999999").unwrap();
    let how = Lane {
        root: &w.root,
        who: &who,
        start: &start,
        say: &say,
    };
    let rows = lane(&how, &urls[..1], &store).unwrap();
    assert_eq!(rows[0]["held"], "unreachable");
    assert_eq!(
        said.lock().unwrap()[0],
        format!("{:26} https://e.org/n0", "unreachable")
    );
    // past the limit, with a remote that refuses: the failure is said and the lane goes on
    std::fs::write(w.home.join("source-archive.unpushed"), "999999999999").unwrap();
    crate::testkit::git(
        &store.dir,
        &["remote", "set-url", "origin", "/no/such/remote.git"],
    );
    store
        .put("x/T", &[("f".to_owned(), b"1".to_vec())], "one")
        .unwrap();
    std::fs::write(w.home.join("source-archive.unpushed"), "999999999999").unwrap();
    let rows = lane(&how, &urls, &store).unwrap();
    assert_eq!(rows.len(), super::RECYCLE_EVERY + 1);
    assert_eq!(rows[1]["keys"], serde_json::json!(["src-a"]));
    assert_eq!(*starts.lock().unwrap(), 1 + 2);
    assert!(said
        .lock()
        .unwrap()
        .iter()
        .any(|l| l.starts_with("push failed: ")));
    let fail = |_: &std::path::Path| -> crate::Result<Box<dyn Client>> {
        Err(Error::new("Error", "no browser"))
    };
    let broken = Lane {
        root: &w.root,
        who: &who,
        start: &fail,
        say: &say,
    };
    assert_eq!(
        lane(&broken, &urls, &store).unwrap_err().message,
        "no browser"
    );
    assert!(lane(&broken, &urls[..0], &store).is_err());
}

// Asserts CITED_PAGES_ARCHIVED.every_page.
#[test]
fn the_backfill_runs_its_lanes_pushes_settles_and_reports() {
    let w = World::new("backfill-all");
    // the fixture's source on a blocked domain is taken out, because it would end its lane with an error
    std::fs::remove_file(
        w.research()
            .join("sources/010-works-cited/00000/0030-grok.html"),
    )
    .unwrap();
    let store = w.store();
    let said = Mutex::new(Vec::new());
    let start =
        |_: &std::path::Path| -> crate::Result<Box<dyn Client>> { Ok(Box::new(Fake::default())) };
    let say = |l: &str| said.lock().unwrap().push(l.to_owned());
    let mut err = String::new();
    let code = backfill(&w.root, 2, &w.joined(&start), &say, &mut err, &store).unwrap();
    let lines = said.lock().unwrap().clone();
    assert!(
        lines[0].starts_with("archive: ")
            && lines[0].ends_with(" cited URL(s) owed a copy, in up to 2 lane(s)")
    );
    assert!(lines.last().unwrap().starts_with("archive coverage: "));
    assert_eq!((code, err.as_str()), (0, ""));
    // a last push that fails keeps the captures and says where they are
    crate::testkit::git(
        &store.dir,
        &["remote", "set-url", "origin", "/no/such/remote.git"],
    );
    l7r_gate_research::fixture::put(
        &w.research(),
        "sources/010-works-cited/00000/0040-more.html",
        "<h3 id=\"more\"><code>more</code></h3>\n<p>https://e.org/more</p>\n",
    );
    assert_eq!(
        backfill(&w.root, 1, &w.joined(&start), &say, &mut err, &store).unwrap(),
        1
    );
    assert!(err.starts_with("archive: the final push failed - "));
    let fail = |_: &std::path::Path| -> crate::Result<Box<dyn Client>> {
        Err(Error::new("Error", "no browser"))
    };
    l7r_gate_research::fixture::put(
        &w.research(),
        "sources/010-works-cited/00000/0050-again.html",
        "<h3 id=\"again\"><code>again</code></h3>\n<p>https://e.org/again</p>\n",
    );
    assert_eq!(
        backfill(&w.root, 1, &fail, &say, &mut err, &store)
            .unwrap_err()
            .message,
        "no browser"
    );
    std::fs::remove_dir_all(w.research().join("sources")).unwrap();
    assert!(backfill(&w.root, 1, &w.joined(&start), &say, &mut err, &store).is_err());
    let mut gone = w.store();
    gone.home = w.dir.path().join("file");
    std::fs::write(&gone.home, "x").unwrap();
    assert!(backfill(&w.root, 1, &w.joined(&start), &say, &mut err, &gone).is_err());
}

// Catches a row that calls its page archived while the copy is on this machine alone: after a last push that failed, or a run killed
// before it.
// Asserts CITED_PAGES_ARCHIVED.every_page.
#[test]
fn a_row_waits_until_its_capture_is_pushed_and_the_next_run_settles_it_unfetched() {
    const PAGE: &str = "https://e.org/more";
    let w = World::new("backfill-waits");
    // one cited page alone, so that the run is short
    std::fs::remove_dir_all(w.research().join("sources/010-works-cited/00000")).unwrap();
    l7r_gate_research::fixture::put(
        &w.research(),
        "sources/010-works-cited/00000/0040-more.html",
        &format!("<h3 id=\"more\"><code>more</code></h3>\n<p>{PAGE}</p>\n"),
    );
    let store = w.store();
    let start = |_: &std::path::Path| -> crate::Result<Box<dyn Client>> {
        let mut fake = Fake::default();
        fake.serve(PAGE, 200, "text/html", b"<p>a</p>");
        fake.renders
            .insert(PAGE.into(), ("M".into(), "shown".into()));
        Ok(Box::new(fake))
    };
    let said = Mutex::new(Vec::new());
    let say = |l: &str| said.lock().unwrap().push(l.to_owned());
    let to = |url: &str| crate::testkit::git(&store.dir, &["remote", "set-url", "origin", url]);
    let owes = || owed(&w.root).unwrap().iter().any(|(u, _)| u == PAGE);
    to("/no/such/remote.git");
    let mut err = String::new();
    let run = |err: &mut String| backfill(&w.root, 1, &w.joined(&start), &say, err, &store);
    assert_eq!(run(&mut err).unwrap(), 1);
    let row = read_row(&w.root, PAGE).unwrap();
    assert_eq!(
        [&row["outcome"], &row["held"]],
        ["pending-upload", "archived"]
    );
    assert!(owes());
    // the lane's line says what the fetch brought
    let line = format!("{:26} {PAGE}", "archived");
    assert!(said.lock().unwrap().contains(&line));
    to(&w.remote.to_string_lossy());
    run(&mut err).unwrap();
    let after = read_row(&w.root, PAGE).unwrap();
    assert_eq!(after["outcome"], "archived");
    assert_eq!(after["path"], row["path"]);
    assert!(!owes());
    let taken = said.lock().unwrap().iter().filter(|l| **l == line).count();
    assert_eq!(taken, 1);
}
