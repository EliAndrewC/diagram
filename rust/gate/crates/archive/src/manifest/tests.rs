// The manifest and the archiving of one URL, on the research crate's test record and a local archive.

use serde_json::{json, Value};

use super::{
    archive_url, capture_base, gm_copies, gm_dir, gm_table, home_of, load_row, now_iso, owed,
    place_gm, read_row, report, row_files, row_path, settle, stamp, sync_gm_copies, write_row,
};
use crate::capture::SERVED_KEPT;
use crate::testkit::{git, Fake, World, PDF};
use l7r_gate_research::record::archive::{url_id, Cited};

fn table(w: &World, files: &Value) {
    std::fs::write(
        w.research().join("archive/gm-copies.json"),
        json!({"files": files}).to_string(),
    )
    .unwrap();
}

#[test]
fn rows_are_sharded_read_and_written_whole() {
    let w = World::new("manifest-rows");
    let u = "https://e.org/a";
    let id = url_id(u);
    assert_eq!(
        row_path(&w.root, u),
        w.research().join(format!("archive/{}/{id}.json", &id[..2]))
    );
    assert_eq!(capture_base(u), format!("{}/{id}", &id[..2]));
    write_row(&w.root, u, &json!({"url": u, "b": [1], "a": "\u{65e5}"})).unwrap();
    assert_eq!(
        std::fs::read_to_string(row_path(&w.root, u)).unwrap(),
        format!("{{\n \"a\": \"\u{65e5}\",\n \"b\": [\n  1\n ],\n \"url\": \"{u}\"\n}}\n")
    );
    for junk in [
        "archive/zz/abc.json",
        "archive/a1/zz.json",
        "archive/a1/.a1.json",
        "archive/a1/abc.txt",
        "archive/abc/abc.json",
    ] {
        l7r_gate_research::fixture::put(&w.research(), junk, "{}");
    }
    std::fs::create_dir_all(w.research().join("archive/a1/ab.json")).unwrap();
    let rows: Vec<String> = row_files(&w.root)
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        rows,
        vec!["a1b2c3d4e5f6.json".to_owned(), format!("{id}.json")]
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>()
    );
    assert_eq!(read_row(&w.root, u).unwrap()["a"], "\u{65e5}");
    assert!(read_row(&w.root, "https://e.org/none").is_none());
    std::fs::write(row_path(&w.root, u), "[1]").unwrap();
    assert!(read_row(&w.root, u).is_none());
    std::fs::write(row_path(&w.root, u), "{bad").unwrap();
    assert!(read_row(&w.root, u).is_none());
    assert_eq!(
        load_row(&row_path(&w.root, u)).unwrap_err().kind,
        "JSONDecodeError"
    );
    std::fs::write(row_path(&w.root, u), b"\xff").unwrap();
    assert_eq!(
        load_row(&row_path(&w.root, u)).unwrap_err().kind,
        "UnicodeDecodeError"
    );
    assert_eq!(load_row(&w.root.join("none")).unwrap_err().kind, "OSError");
    std::fs::write(w.research().join("archive/zz-file"), "x").unwrap();
    let blocked = w.research().join("archive/zz-file/a");
    assert!(std::fs::create_dir_all(&blocked).is_err());
    let mut root2 = w.root.clone();
    root2.push("nowhere");
    std::fs::create_dir_all(root2.join("research")).unwrap();
    std::fs::write(root2.join("research/archive"), "a file").unwrap();
    assert_eq!(
        write_row(&root2, u, &json!({})).unwrap_err().kind,
        "OSError"
    );
    let row = row_path(&w.root, "https://e.org/tmp-dir");
    let tmp = row.with_file_name(format!(
        ".{}.{}.tmp",
        row.file_name().unwrap().to_string_lossy(),
        std::process::id()
    ));
    std::fs::create_dir_all(&tmp).unwrap();
    assert_eq!(
        write_row(&w.root, "https://e.org/tmp-dir", &json!({}))
            .unwrap_err()
            .kind,
        "OSError"
    );
    std::fs::create_dir_all(row_path(&w.root, "https://e.org/dir-row")).unwrap();
    assert_eq!(
        write_row(&w.root, "https://e.org/dir-row", &json!({}))
            .unwrap_err()
            .kind,
        "OSError"
    );
}

#[test]
fn the_gms_table_its_keys_and_a_copy_placed_once() {
    let w = World::new("manifest-gm");
    assert!(gm_table(&w.root).unwrap().is_empty());
    std::fs::write(w.research().join("archive/gm-copies.json"), "{bad").unwrap();
    assert_eq!(gm_table(&w.root).unwrap_err().kind, "JSONDecodeError");
    std::fs::write(w.research().join("archive/gm-copies.json"), "{}").unwrap();
    assert_eq!(gm_table(&w.root).unwrap_err().kind, "KeyError");
    std::fs::write(
        w.research().join("archive/gm-copies.json"),
        "{\"files\": 1}",
    )
    .unwrap();
    assert_eq!(gm_table(&w.root).unwrap_err().kind, "TypeError");
    assert!(gm_copies(&w.root).is_err());
    table(
        &w,
        &json!({"z.pdf": {"keys": ["k1", "k2"]}, "a.pdf": {"keys": ["k1"]}, "n.txt": {}}),
    );
    assert_eq!(
        gm_copies(&w.root).unwrap(),
        vec![
            (
                "k1".to_owned(),
                vec!["a.pdf".to_owned(), "z.pdf".to_owned()]
            ),
            ("k2".to_owned(), vec!["z.pdf".to_owned()])
        ]
    );
    assert!(!gm_dir().as_os_str().is_empty());
    let store = w.store();
    std::fs::write(w.gm.join("a.PDF"), PDF).unwrap();
    std::fs::write(w.gm.join("e.pdf"), b"not a pdf").unwrap();
    std::fs::create_dir_all(w.gm.join("folder")).unwrap();
    std::fs::write(w.gm.join("folder/x"), "x").unwrap();
    assert_eq!(
        place_gm(&store, "a.PDF", &json!({})).unwrap(),
        "gm-copies/a.PDF"
    );
    assert_eq!(
        std::fs::read_to_string(store.dir.join("gm-copies/a.PDF.txt")).unwrap(),
        "Hello PDF\n\u{c}"
    );
    assert_eq!(
        place_gm(&store, "a.PDF", &json!({})).unwrap(),
        "gm-copies/a.PDF"
    );
    assert_eq!(
        place_gm(&store, "e.pdf", &json!({"archived": ""})).unwrap(),
        "gm-copies/e.pdf"
    );
    assert!(!store.dir.join("gm-copies/e.pdf.txt").exists());
    assert_eq!(
        place_gm(&store, "folder", &json!({"archived": "elsewhere/folder"})).unwrap(),
        "elsewhere/folder"
    );
    assert_eq!(place_gm(&store, "missing", &json!({})).unwrap(), "");
    std::fs::write(w.gm.join("sealed.pdf"), PDF).unwrap();
    std::fs::set_permissions(
        w.gm.join("sealed.pdf"),
        std::os::unix::fs::PermissionsExt::from_mode(0o000),
    )
    .unwrap();
    assert!(place_gm(&store, "sealed.pdf", &json!({})).is_err());
    std::fs::set_permissions(
        w.gm.join("sealed.pdf"),
        std::os::unix::fs::PermissionsExt::from_mode(0o644),
    )
    .unwrap();
    assert_eq!(
        w.subjects()[..2],
        [
            "the GM's downloaded copy: elsewhere/folder",
            "the GM's downloaded copy: gm-copies/e.pdf"
        ]
    );
    std::fs::remove_file(store.dir.join("gm-copies/a.PDF")).unwrap();
    std::fs::create_dir_all(store.dir.join("gm-copies/a.PDF")).unwrap();
    std::fs::remove_file(w.gm.join("e.pdf")).unwrap();
    std::fs::create_dir_all(w.gm.join("e.pdf")).unwrap();
    std::fs::remove_dir_all(store.dir.join("gm-copies/e.pdf")).ok();
    std::fs::remove_file(store.dir.join("gm-copies/e.pdf")).ok();
    assert_eq!(
        place_gm(&store, "e.pdf", &json!({})).unwrap(),
        "gm-copies/e.pdf"
    );
}

#[test]
fn the_times_are_utc() {
    let s = stamp();
    assert_eq!((s.len(), &s[8..9], &s[15..]), (16, "T", "Z"));
    let i = now_iso();
    assert!(i.ends_with("+00:00") && i.len() == 25, "{i}");
    // a root that holds no repository has its own `.tooling`, unless the variable moves it
    let home = home_of(&std::path::PathBuf::from("/m"));
    assert_eq!(
        home,
        std::env::var_os("KARO_SOURCES_HOME")
            .map_or_else(|| std::path::PathBuf::from("/m/.tooling"), Into::into)
    );
}

#[test]
fn one_url_archived_its_capture_committed_its_gms_copies_placed_and_its_row_written() {
    let w = World::new("manifest-url");
    let store = w.store();
    let mut fake = Fake::default();
    fake.serve("https://e.org/a", 200, "text/html", b"<p>a</p>");
    fake.renders
        .insert("https://e.org/a".into(), ("M".into(), "shown".into()));
    table(&w, &json!({"g.pdf": {"keys": ["src-a"]}}));
    std::fs::write(w.gm.join("g.pdf"), b"x").unwrap();
    let who = Cited {
        keys: vec!["src-a".into()],
        notes: vec!["0001-paddies.notes.html".into()],
    };
    let row = archive_url(&w.root, "https://e.org/a).", &who, &mut fake, &store, true).unwrap();
    assert_eq!(row["outcome"], "archived");
    assert_eq!(row["gm_copies"], json!(["gm-copies/g.pdf"]));
    let path = row["path"].as_str().unwrap().to_owned();
    assert_eq!(row["first"], path.as_str());
    let capture: Value = serde_json::from_str(
        &std::fs::read_to_string(store.dir.join(&path).join("capture.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(capture["keys"], json!(["src-a"]));
    assert_eq!(
        capture.as_object().unwrap().keys().next_back().unwrap(),
        "parts"
    );
    assert_eq!(
        w.subjects()[..2],
        [
            "the GM's downloaded copy: gm-copies/g.pdf",
            "archived: https://e.org/a"
        ]
    );
    assert!(git(&w.remote, &["log", "--format=%s"]).starts_with("the GM's"));
    // the same URL, dead now: there is no new capture, so the path, the first capture and the copies stay. The push fails, so the row waits
    // for it
    git(
        &store.dir,
        &["remote", "set-url", "origin", "/no/such/remote.git"],
    );
    fake.gets.clear();
    let again = archive_url(
        &w.root,
        "https://e.org/a",
        &Cited::default(),
        &mut fake,
        &store,
        true,
    )
    .unwrap();
    assert_eq!(
        (again["path"].as_str(), again["first"].as_str()),
        (Some(path.as_str()), Some(path.as_str()))
    );
    assert_eq!(again["held"], "archived");
    assert_eq!(again["outcome"], "pending-upload");
    assert!(again["reason"]
        .as_str()
        .unwrap()
        .starts_with("push failed: "));
    assert_eq!(again["gm_copies"], json!(["gm-copies/g.pdf"]));
}

// Apart from the test above, on a world of its own: the two together would take longer than the tenth of a second a test may.
// Asserts PAGE_FETCH_CHECKED_FIRST.blocked_never_stored.
#[test]
fn a_dead_page_keeps_the_caches_text_and_a_blocked_url_or_a_bad_table_is_refused() {
    let world = World::new("manifest-dead");
    let w = &world;
    let store = &w.store();
    let fake = &mut Fake::default();
    // not pushed; the page cache's text is kept in place of a dead page
    let how = l7r_gate_research::pages::Stored {
        fetched: None,
        exact: true,
        origin: "fetch",
    };
    l7r_gate_research::pages::put(
        &store.home,
        "https://e.org/dead",
        "cached words",
        &how,
        &w.research(),
    )
    .unwrap();
    let dead = archive_url(
        &w.root,
        "https://e.org/dead",
        &Cited::default(),
        fake,
        store,
        false,
    )
    .unwrap();
    assert_eq!(
        [&dead["outcome"], &dead["held"], &dead["reason"]],
        ["pending-upload", "unreachable", "not pushed yet"]
    );
    let first = dead["first"].as_str().unwrap();
    assert_eq!(
        std::fs::read_to_string(store.dir.join(first).join("page-cache-text.txt")).unwrap(),
        "cached words"
    );
    assert_eq!(
        archive_url(
            &w.root,
            "https://grokipedia.com/page/Q",
            &Cited::default(),
            fake,
            store,
            true
        )
        .unwrap_err()
        .kind,
        "Blocked"
    );
    std::fs::write(w.research().join("archive/gm-copies.json"), "{").unwrap();
    assert!(archive_url(
        &w.root,
        "https://e.org/b",
        &Cited::default(),
        fake,
        store,
        true
    )
    .is_err());
}

// The rows for the tests of the sync: one partial, one archived, and one of another key.
fn three_rows(w: &World) {
    write_row(&w.root, "https://e.org/a", &json!({"url": "https://e.org/a", "keys": ["src-a"], "outcome": "partial", "gm_copies": ["old"]})).unwrap();
    write_row(
        &w.root,
        "https://e.org/x",
        &json!({"url": "https://e.org/x", "keys": ["src-a", "k2"], "outcome": "archived"}),
    )
    .unwrap();
    write_row(
        &w.root,
        "https://e.org/y",
        &json!({"url": "https://e.org/y", "keys": ["other"], "outcome": "unreachable"}),
    )
    .unwrap();
}

#[test]
fn the_gms_copies_told_to_their_rows_the_held_rows_settled_and_the_coverage_reported() {
    let w = World::new("manifest-sync");
    let store = w.store();
    three_rows(&w);
    table(
        &w,
        &json!({"g.pdf": {"keys": ["src-a", "k2"]}, "h.pdf": {"keys": ["k2"]}, "gone.pdf": {"keys": ["other"]}}),
    );
    std::fs::write(w.gm.join("g.pdf"), b"x").unwrap();
    std::fs::write(w.gm.join("h.pdf"), b"y").unwrap();
    assert_eq!(sync_gm_copies(&w.root, &store).unwrap(), 3);
    let a = read_row(&w.root, "https://e.org/a").unwrap();
    assert_eq!(
        (a["outcome"].clone(), a["gm_copies"].clone()),
        (json!("archived-gm-copy"), json!(["gm-copies/g.pdf", "old"]))
    );
    assert_eq!(
        read_row(&w.root, "https://e.org/x").unwrap()["gm_copies"],
        json!(["gm-copies/g.pdf", "gm-copies/h.pdf"])
    );
    assert_eq!(
        read_row(&w.root, "https://e.org/y").unwrap()["outcome"],
        "unreachable"
    );
    assert_eq!(sync_gm_copies(&w.root, &store).unwrap(), 0);
}

// Apart from the test above, on a world of its own: the pushes of both would take longer than the tenth of a second a test may.
#[test]
fn a_sync_whose_push_is_refused_or_whose_row_will_not_read_fails() {
    let w = World::new("manifest-sync-fails");
    let store = w.store();
    three_rows(&w);
    git(
        &store.dir,
        &["remote", "set-url", "origin", "/no/such/remote.git"],
    );
    std::fs::write(w.gm.join("new.pdf"), b"z").unwrap();
    table(&w, &json!({"new.pdf": {"keys": ["src-a"]}}));
    let err = sync_gm_copies(&w.root, &store).unwrap_err();
    assert_eq!(err.kind, "RuntimeError");
    // a copy that is not pushed is named in no row; the next sync names it
    let a = || read_row(&w.root, "https://e.org/a").unwrap()["outcome"].clone();
    assert_eq!(a(), "partial");
    git(
        &store.dir,
        &["remote", "set-url", "origin", &w.remote.to_string_lossy()],
    );
    sync_gm_copies(&w.root, &store).unwrap();
    assert_eq!(a(), "archived-gm-copy");
    write_row(
        &w.root,
        "https://e.org/z",
        &json!({"url": "https://e.org/z", "keys": ["src-a"]}),
    )
    .unwrap();
    assert_eq!(
        sync_gm_copies(&w.root, &store).unwrap_err().message,
        "'outcome'"
    );
    std::fs::write(row_path(&w.root, "https://e.org/z"), "{").unwrap();
    assert!(sync_gm_copies(&w.root, &store).is_err());
    std::fs::remove_file(row_path(&w.root, "https://e.org/z")).unwrap();
}

// Apart from the tests of the sync, on a world of its own: together they would take longer than the tenth of a second a test may.
#[test]
fn the_held_rows_settled_and_the_coverage_reported() {
    let world = World::new("manifest-settle");
    let w = &world;
    write_row(
        &w.root,
        "https://e.org/y",
        &json!({"url": "https://e.org/y", "keys": ["other"], "outcome": "unreachable"}),
    )
    .unwrap();
    // rows that wait for an upload, one with its outcome held and one with none, and a row that is done
    write_row(&w.root, "https://e.org/a", &json!({"url": "https://e.org/a", "outcome": "pending-upload", "held": "archived", "reason": "push failed"})).unwrap();
    write_row(
        &w.root,
        "https://e.org/x",
        &json!({"url": "https://e.org/x", "outcome": "pending-upload", "held": ""}),
    )
    .unwrap();
    assert_eq!(settle(&w.root).unwrap(), 1);
    assert_eq!(
        read_row(&w.root, "https://e.org/a").unwrap(),
        json!({"outcome": "archived", "reason": "", "url": "https://e.org/a"})
            .as_object()
            .unwrap()
            .clone()
    );
    let owed_now: Vec<String> = owed(&w.root).unwrap().into_iter().map(|(u, _)| u).collect();
    assert!(
        owed_now.contains(&"https://github.com/x/l7r.md".to_owned())
            && !owed_now.contains(&"https://e.org/a".to_owned())
    );
    write_row(
        &w.root,
        "https://github.com/x/l7r.md",
        &json!({"url": "u", "outcome": null, "reason": 5}),
    )
    .unwrap();
    assert!(owed(&w.root)
        .unwrap()
        .iter()
        .any(|(u, _)| u == "https://github.com/x/l7r.md"));
    write_row(
        &w.root,
        "https://github.com/x/l7r.md",
        &json!({"url": "u", "outcome": "partial", "reason": 5}),
    )
    .unwrap();
    let mut out = String::new();
    assert_eq!(report(&w.root, &mut out).unwrap(), 1);
    assert!(out.starts_with("archive coverage: "), "{out}");
    assert!(out.contains("  partial     https://github.com/x/l7r.md - 5\n"));
    assert!(out.contains("  no row: "), "{out}");
    write_row(&w.root, "https://github.com/x/l7r.md", &json!({"url": "u"})).unwrap();
    assert_eq!(
        report(&w.root, &mut String::new()).unwrap_err().message,
        "'outcome'"
    );
    std::fs::write(row_path(&w.root, "https://github.com/x/l7r.md"), "{").unwrap();
    assert!(report(&w.root, &mut String::new()).is_err());
    assert!(owed(&w.root).is_err());
    assert!(settle(&w.root).is_err());
}

// A page archived once and gone since keeps its copy: a later capture that brings nothing takes no copy away.
#[test]
fn an_earlier_copy_stands_when_the_page_cannot_be_had_again() {
    let w = World::new("manifest-kept");
    let url = "https://e.org/gone";
    let had = json!({"url": url, "keys": [], "outcome": "archived", "path": "e1/x/t", "reason": "", "captured": "2026-11-01"});
    write_row(&w.root, url, &had).unwrap();
    let who = Cited {
        keys: vec!["src-g".into()],
        notes: Vec::new(),
    };
    let row = archive_url(&w.root, url, &who, &mut Fake::default(), &w.store(), false).unwrap();
    assert_eq!(
        [&row["held"], &row["path"], &row["keys"], &row["captured"]],
        [
            &json!("archived"),
            &json!("e1/x/t"),
            &json!(["src-g"]),
            &json!("2026-11-01")
        ]
    );
    assert_eq!(read_row(&w.root, url).unwrap(), row);
}

// A row that calls a bot check a copy loses it when the page is asked again and does not come; a true first capture stays named.
#[test]
fn a_bot_check_archived_as_a_copy_does_not_stand() {
    let w = World::new("manifest-walled");
    let store = w.store();
    let url = "https://e.org/walled";
    for (at, text) in [("e1/x/wall", "Robot or human?"), ("e1/x/true", "the page")] {
        std::fs::create_dir_all(store.dir.join(at)).unwrap();
        std::fs::write(store.dir.join(at).join("text.txt"), text).unwrap();
    }
    for (first, kept) in [("e1/x/wall", ""), ("e1/x/true", "e1/x/true")] {
        let had = json!({"url": url, "outcome": "archived", "path": "e1/x/wall", "first": first, "reason": ""});
        let mut row = had.as_object().unwrap().clone();
        assert!(super::drop_stand_ins(url, &mut row, &store.dir));
        assert_eq!((&row["path"], &row["first"]), (&json!(""), &json!(kept)));
    }
    // nor does the site's front page, whatever its words; a copy whose landing is the page's own stands
    for (landed, first, was, path, kept) in [
        ("https://e.org/home.html", "e1/x/true", true, "", ""),
        (
            "https://e.org/home.html",
            "e1/x/older",
            true,
            "",
            "e1/x/older",
        ),
        (
            "https://e.org/walled/",
            "e1/x/true",
            false,
            "e1/x/true",
            "e1/x/true",
        ),
        (
            "a file a session downloaded",
            "e1/x/true",
            false,
            "e1/x/true",
            "e1/x/true",
        ),
    ] {
        let had = json!({"path": "e1/x/true", "first": first, "final_url": landed});
        let mut row = had.as_object().unwrap().clone();
        let dropped = super::drop_stand_ins(url, &mut row, &store.dir);
        assert_eq!(dropped, was, "{landed}");
        assert_eq!((&row["path"], &row["first"]), (&json!(path), &json!(kept)));
    }
    let had = json!({"url": url, "outcome": "archived", "path": "e1/x/wall", "first": "e1/x/wall", "reason": ""});
    write_row(&w.root, url, &had).unwrap();
    let mut gone = Fake::default();
    let row = archive_url(
        &w.root,
        url,
        &Cited::default(),
        &mut gone,
        &w.store(),
        false,
    )
    .unwrap();
    assert_eq!(
        [&row["held"], &row["path"], &row["first"]],
        [&json!("unreachable"), &json!(""), &json!("")]
    );
}

// An old snapshot whose text is only the archive's offline notice still holds the page in its bytes, and is the copy when no other comes.
#[test]
fn a_snapshots_own_bytes_are_the_copy_where_its_text_was_a_notice() {
    const NOTICE: &str = "Internet Archive services are temporarily offline.";
    let w = World::new("manifest-behind");
    let store = w.store();
    let url = "https://e.org/entry";
    let old = |outcome: &str| json!({"url": url, "outcome": outcome, "path": "e2/x/old", "first": "e2/x/old", "captured": "2026-12-25", "reason": "gone"});
    let at = store.dir.join("e2/x/old");
    std::fs::create_dir_all(&at).unwrap();
    let hold = |text: &str, served: &str, record: &str| {
        std::fs::write(at.join("text.txt"), text).unwrap();
        std::fs::write(at.join("served.html"), served).unwrap();
        std::fs::write(at.join("capture.json"), record).unwrap();
    };
    let row = old("archived-earlier-snapshot");
    let row = row.as_object().unwrap();
    let record = r#"{"sha256": "abc", "final_url": "https://web.archive.org/x"}"#;
    // no page behind it: the text is the page's own, the bytes are a wall's or empty, the record will not read
    for (text, served, record) in [
        ("the page", "<p>the entry</p>", record),
        (NOTICE, "<p>Robot or human?</p>", record),
        (NOTICE, "<p></p>", record),
        (NOTICE, "<p>the entry</p>", "[]"),
    ] {
        hold(text, served, record);
        assert!(super::page_behind(row, &store.dir).is_none(), "{served}");
    }
    hold(NOTICE, "<p>the entry</p>", record);
    // a live capture whose view was walled and whose bytes are the page says no more than it holds
    let live = old("archived");
    let live = super::page_behind(live.as_object().unwrap(), &store.dir).unwrap();
    assert_eq!(
        (live.outcome.as_str(), live.reason.as_str()),
        ("partial", SERVED_KEPT)
    );
    write_row(&w.root, url, &old("archived-earlier-snapshot")).unwrap();
    let mut gone = Fake::default();
    let row = archive_url(&w.root, url, &Cited::default(), &mut gone, &store, false).unwrap();
    assert_eq!(row["held"], "archived-earlier-snapshot");
    assert_eq!(
        [&row["captured"], &row["held_reason"]],
        ["2026-12-25", "gone"]
    );
    assert_eq!(row["sha256"], "abc");
    let path = row["path"].as_str().unwrap();
    assert_ne!(path, "e2/x/old");
    assert_eq!(row["first"], path);
    let text = std::fs::read_to_string(store.dir.join(path).join("text.txt")).unwrap();
    assert_eq!(text, "the entry");
}

// Catches a waiting copy lost to a later fetch that failed, a settled row that no longer says why its page could not be had, and a
// waiting row that the GM's copy does not reach.
#[test]
fn a_waiting_row_keeps_its_copy_its_reason_and_takes_the_gms_copy() {
    let w = World::new("manifest-waiting");
    let store = w.store();
    let url = "https://e.org/w";
    let mut row = json!({"url": url, "keys": ["src-a"], "outcome": "pending-upload", "held": "archived", "held_reason": "", "held_since": "2026-12-01", "path": "e1/x/t", "captured": "2026-11-01", "reason": "not pushed yet"});
    write_row(&w.root, url, &row).unwrap();
    let mut gone = Fake::default();
    let again = archive_url(&w.root, url, &Cited::default(), &mut gone, &store, false).unwrap();
    assert_eq!(
        [&again["held"], &again["path"], &again["captured"]],
        ["archived", "e1/x/t", "2026-11-01"]
    );
    assert_ne!(again["held_since"], "2026-12-01");
    row["held"] = json!("unreachable");
    row["held_reason"] = json!("HTTP 404");
    write_row(&w.root, url, &row).unwrap();
    assert_eq!(settle(&w.root).unwrap(), 1);
    let settled = json!({"url": url, "keys": ["src-a"], "outcome": "unreachable", "path": "e1/x/t", "captured": "2026-11-01", "reason": "HTTP 404"});
    assert_eq!(Value::Object(read_row(&w.root, url).unwrap()), settled);
    write_row(&w.root, url, &row).unwrap();
    table(&w, &json!({"g.pdf": {"keys": ["src-a"]}}));
    std::fs::write(w.gm.join("g.pdf"), b"x").unwrap();
    sync_gm_copies(&w.root, &store).unwrap();
    let row = read_row(&w.root, url).unwrap();
    assert_eq!(
        [&row["outcome"], &row["held"]],
        ["pending-upload", "archived-gm-copy"]
    );
}
