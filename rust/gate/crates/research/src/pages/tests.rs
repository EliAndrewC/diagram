use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use karo_os::tempdir::TempDir;
use serde_json::json;

use super::{
    archived_text, bot_check, cached, entry_dir, parts, put, refresh_wanted, wrapped, CachedPages,
    Inner, Stored,
};
use crate::verbatim::fetch::{Pages, Response, Transport};

const LIST: &str = r#"{"domains": [{"domain": "bad.example", "reason": "machine text", "approved": {"date": "2026-10-02", "words": "block it"}}]}"#;

fn record(d: &Path) -> std::path::PathBuf {
    let r = d.join("research");
    std::fs::create_dir_all(&r).unwrap();
    std::fs::write(r.join("blocked-domains.json"), LIST).unwrap();
    r
}

#[test]
fn a_page_is_saved_a_sentence_to_a_line_in_parts() {
    assert_eq!(
        wrapped("One. Two!  Three? 3.5 m\u{3002}\u{6b21}\u{306e}\u{6587}\u{3002} last"),
        "One.\nTwo!\nThree?\n3.5 m\u{3002}\n\u{6b21}\u{306e}\u{6587}\u{3002}\nlast\n"
    );
    assert_eq!(wrapped("  "), "\n");
    assert_eq!(
        parts("ab\ncdefgh\nij\r\nk\x1cl", 4),
        ["ab\n", "cdef", "gh\n", "ij\r\n", "k\x1cl"]
    );
    assert!(parts("", 4).is_empty());
    assert_eq!(parts("abc", 4), ["abc"]);
}

// Asserts PAGE_FETCH_CHECKED_FIRST.blocked_never_stored.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one page through the cache's whole life, stored, aged and read again"
)]
fn a_page_is_stored_and_read_back_while_it_is_young() {
    let d = TempDir::new("research-cache");
    let rec = record(&d);
    let home = d.join("home");
    let how = Stored {
        fetched: None,
        exact: true,
        origin: "fetch",
    };
    let long = "A sentence. ".repeat(4000);
    let got = put(&home, "https://www.a.org/p/", &long, &how, &rec).unwrap();
    assert_eq!(
        got.files,
        (1..=3)
            .map(|k| format!("page.p{k}.txt"))
            .collect::<Vec<_>>()
    );
    let short = put(&home, "https://a.org/p", "short", &how, &rec).unwrap();
    assert_eq!(short.files, ["page.txt"]);
    let hit = cached(&home, "http://a.org/p", 7.0, true).unwrap().unwrap();
    assert_eq!(
        (hit.text.as_str(), hit.files.clone()),
        ("short", vec!["page.txt".to_owned()])
    );
    assert!(hit.fetched().ends_with("+00:00"));
    assert_eq!(hit.meta["chars"], json!(5));
    assert!(cached(&home, "https://none.org", 7.0, false)
        .unwrap()
        .is_none());
    assert!(put(&home, "https://bad.example/x", "t", &how, &rec)
        .unwrap_err()
        .message
        .contains("the page cache refused"));
    let dir = entry_dir(&home, "https://a.org/p");
    let meta = |m: serde_json::Value| std::fs::write(dir.join("meta.json"), m.to_string()).unwrap();
    meta(json!({"fetched": "2020-01-01T00:00:00+00:00", "exact": true}));
    assert!(cached(&home, "https://a.org/p", 7.0, false)
        .unwrap()
        .is_none());
    meta(json!({"fetched": "2099-01-01T00:00:00+00:00", "exact": false}));
    assert!(cached(&home, "https://a.org/p", 7.0, true)
        .unwrap()
        .is_none());
    assert!(cached(&home, "https://a.org/p", 7.0, false)
        .unwrap()
        .is_some());
    std::fs::write(dir.join("page.p10.txt"), "x").unwrap();
    std::fs::write(dir.join("page.p2.txt"), "x").unwrap();
    assert_eq!(
        cached(&home, "https://a.org/p", 7.0, false)
            .unwrap()
            .unwrap()
            .files,
        ["page.txt", "page.p2.txt", "page.p10.txt"]
    );
    for (bad, kind) in [
        (json!([1]), "TypeError"),
        (json!({}), "KeyError"),
        (json!({"fetched": 5}), "TypeError"),
        (json!({"fetched": "nope"}), "ValueError"),
        (json!({"fetched": "2026-01-01T00:00:00"}), "TypeError"),
    ] {
        meta(bad);
        assert_eq!(
            cached(&home, "https://a.org/p", 7.0, false)
                .unwrap_err()
                .kind,
            kind
        );
    }
    std::fs::write(dir.join("meta.json"), "{").unwrap();
    assert!(cached(&home, "https://a.org/p", 7.0, false)
        .unwrap()
        .is_none());
    std::fs::write(dir.join("meta.json"), [0xff]).unwrap();
    assert_eq!(
        cached(&home, "https://a.org/p", 7.0, false)
            .unwrap_err()
            .kind,
        "UnicodeDecodeError"
    );
    meta(json!({"fetched": "2099-01-01T00:00:00+00:00"}));
    std::fs::remove_file(dir.join("text.txt")).unwrap();
    assert!(cached(&home, "https://a.org/p", 7.0, false)
        .unwrap()
        .is_none());
    std::fs::create_dir_all(dir.join("page.txt.d")).unwrap();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o500)).unwrap();
    assert_eq!(
        put(&home, "https://a.org/p", "t", &how, &rec)
            .unwrap_err()
            .kind,
        "OSError"
    );
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::create_dir_all(dir.join("text.txt/inner")).unwrap();
    assert_eq!(
        put(&home, "https://a.org/p", "t", &how, &rec)
            .unwrap_err()
            .kind,
        "OSError"
    );
    std::fs::write(d.join("blocker"), "").unwrap();
    assert_eq!(
        put(&d.join("blocker"), "https://a.org/q", "t", &how, &rec)
            .unwrap_err()
            .kind,
        "OSError"
    );
}

// Asserts ARCHIVE_READ_BEFORE_WEB.live_first_in_scripts.
#[test]
fn the_archive_behind_a_page() {
    let d = TempDir::new("research-archived");
    let uid = karo_base::cited_url::url_id("https://a.org/doc.pdf");
    let row = d.join("root/research/archive").join(&uid[..2]);
    std::fs::create_dir_all(&row).unwrap();
    std::fs::create_dir_all(d.join("store/cap")).unwrap();
    std::fs::write(d.join("store/cap/text.txt"), "the text\r\nof it").unwrap();
    std::fs::write(
        row.join(format!("{uid}.json")),
        json!({"path": "cap", "captured": "20261002T121317Z"}).to_string(),
    )
    .unwrap();
    let got = archived_text(
        "https://a.org/doc.pdf#p2",
        &d.join("root"),
        &d.join("store"),
    )
    .unwrap();
    assert_eq!(got, ("the text\nof it".to_owned(), "20261002T1".to_owned()));
    // Catches a quotation missed because it stands in the page cache's text alone, beside a served page that lacks it or by itself.
    let read = || archived_text("https://a.org/doc.pdf", &d.join("root"), &d.join("store"));
    std::fs::write(d.join("store/cap/page-cache-text.txt"), "the prices").unwrap();
    assert_eq!(read().unwrap().0, "the text\nof it\n\nthe prices");
    std::fs::remove_file(d.join("store/cap/text.txt")).unwrap();
    assert_eq!(read().unwrap().0, "the prices");
    std::fs::remove_file(d.join("store/cap/page-cache-text.txt")).unwrap();
    assert!(read().is_none());
    std::fs::write(d.join("store/cap/text.txt"), "  ").unwrap();
    assert!(archived_text("https://a.org/doc.pdf", &d.join("root"), &d.join("store")).is_none());
    std::fs::write(row.join(format!("{uid}.json")), "{\"path\": 5}").unwrap();
    assert!(archived_text("https://a.org/doc.pdf", &d.join("root"), &d.join("store")).is_none());
    assert!(archived_text("https://none.org", &d.join("root"), &d.join("store")).is_none());
}

// One canned answer: the content type and body, or the failure.
type Answer = Result<(&'static str, &'static [u8]), &'static str>;

struct Answers(Vec<(&'static str, Answer)>);

impl Transport for Answers {
    fn open(&mut self, url: &str) -> Result<Response, String> {
        let (_, got) = self
            .0
            .iter()
            .find(|(u, _)| *u == url)
            .copied()
            .unwrap_or(("", Err("URLError: x")));
        got.map(|(t, b)| Response {
            content_type: t.into(),
            charset: String::new(),
            body: b.to_vec(),
        })
        .map_err(str::to_owned)
    }
}

// Asserts ARCHIVE_READ_BEFORE_WEB.live_first_in_scripts.
// Asserts PAGE_FETCH_CHECKED_FIRST.blocked_fetch_refused.
#[test]
fn the_cache_before_the_network_and_the_archive_behind_it() {
    let d = TempDir::new("research-cached-pages");
    let rec = record(&d);
    let home = d.join("home");
    let net = Answers(vec![
        ("http://a.org/p", Ok(("text/html", b"<p>live</p>"))),
        ("http://a.org/d.pdf", Ok(("application/pdf", b""))),
    ]);
    let mut pages = CachedPages::new(
        Inner::Pages(Pages::new(None, Box::new(net))),
        &home,
        false,
        false,
        &d,
        &rec,
    );
    let blocked = pages.get("https://bad.example/x").unwrap();
    assert!(blocked.blocked && blocked.why.starts_with("a fetch refused"));
    assert_eq!(pages.get("http://a.org/p").unwrap().text, "live");
    assert!(pages.get("http://a.org/p").unwrap().cached.is_some());
    let uid = karo_base::cited_url::url_id("http://a.org/d.pdf");
    std::fs::create_dir_all(d.join("research/archive").join(&uid[..2])).unwrap();
    std::fs::write(
        d.join("research/archive")
            .join(&uid[..2])
            .join(format!("{uid}.json")),
        r#"{"path": "c", "captured": "2026-10-02"}"#,
    )
    .unwrap();
    std::fs::create_dir_all(home.join("source-archive/c")).unwrap();
    std::fs::write(home.join("source-archive/c/text.txt"), "kept text").unwrap();
    let kept = pages.get("http://a.org/d.pdf").unwrap();
    assert_eq!(
        (kept.text.as_str(), kept.archived.as_deref(), kept.live),
        ("kept text", Some("2026-10-02"), true)
    );
    assert_eq!(pages.get("http://z.org/").unwrap().state, "UNFETCHABLE");
    assert_eq!(
        pages.refused(),
        vec![("z.org".to_owned(), "URLError: x".to_owned())]
    );
    assert!(pages.get("research/x").unwrap().state == "OWN");
    assert!(pages.get("http://[bad/x").is_err());
    let mut none = CachedPages::new(Inner::NotCached, &home, true, false, &d, &rec);
    assert_eq!(none.get("http://a.org/p").unwrap().state, "NOT-CACHED");
    assert!(none.refused().is_empty());
    std::fs::write(rec.join("blocked-domains.json"), "{").unwrap();
    assert!(none.get("http://a.org/p").is_err());
    std::fs::write(rec.join("blocked-domains.json"), LIST).unwrap();
    std::fs::write(entry_dir(&home, "http://a.org/p").join("meta.json"), "[]").unwrap();
    assert!(
        CachedPages::new(Inner::NotCached, &home, false, false, &d, &rec)
            .get("http://a.org/p")
            .is_err()
    );
    let failing = Answers(vec![("http://w.org/p", Ok(("text/html", b"<p>w</p>")))]);
    let mut store_fails = CachedPages::new(
        Inner::Pages(Pages::new(None, Box::new(failing))),
        &d.join("blocked-home"),
        false,
        false,
        &d,
        &rec,
    );
    std::fs::write(d.join("blocked-home"), "a file").unwrap();
    assert!(store_fails.get("http://w.org/p").is_err());
    assert!(!refresh_wanted());
}

// A host's bot-check page (an Anubis challenge) is not the page: a cached one is passed over, a fetched one is never stored, and the
// archive's copy is read behind it.
// Asserts ARCHIVE_READ_BEFORE_WEB.live_first_in_scripts.
#[test]
fn a_bot_check_page_is_not_the_page_and_the_archive_is_read_behind_it() {
    const ANUBIS: &[u8] = b"<p>Loading... Anubis could not load its JavaScript. This site uses Anubis, a tool which filters out harmful bots. We\xe2\x80\x99re currently verifying that you\xe2\x80\x99re not a robot.</p>";
    assert!(bot_check(&String::from_utf8_lossy(ANUBIS)));
    assert!(bot_check(
        "Just a moment... Enable JavaScript and cookies to continue"
    ));
    // the walls the archive held as copies on 2026-12-26, as their captures' text.txt has them
    for wall in [
        "Checking your browser\nThis will only take a few seconds...",
        "Robot or human?\n\nActivate and hold the button to confirm that you\u{2019}re human.",
        "www.cambridge.org\nPerforming security verification\n\nThis website uses a security service",
        "Verification required!\n\nIn order to better serve you, please complete this challenge.",
        "Temporarily Offline\n\nInternet Archive services are temporarily offline.",
        "Confirm you are human\nWe need to check you're not a robot before you can enter this site.",
        "Calculating...\nDifficulty: 2, Speed: 0kH/s\n\nProtected by Anubis From Techaro.",
    ] {
        assert!(bot_check(wall), "{wall}");
    }
    assert!(!bot_check(
        "You can translate and display in the same language as the web browser language."
    ));
    assert!(!bot_check(
        "Anubis, the jackal god, guards the dead; robots are a modern word."
    ));
    assert!(!bot_check(&format!(
        "{} verifying that you're not a robot",
        "a real page. ".repeat(400)
    )));
    let d = TempDir::new("research-bot-check");
    let rec = record(&d);
    let home = d.join("home");
    let url = "https://j.org/eue/1039";
    let uid = karo_base::cited_url::url_id(url);
    std::fs::create_dir_all(d.join("research/archive").join(&uid[..2])).unwrap();
    std::fs::write(
        d.join("research/archive")
            .join(&uid[..2])
            .join(format!("{uid}.json")),
        r#"{"path": "t", "captured": "2026-10-02T00:00:00Z"}"#,
    )
    .unwrap();
    std::fs::create_dir_all(home.join("source-archive/t")).unwrap();
    std::fs::write(
        home.join("source-archive/t/text.txt"),
        "the passage verbatim",
    )
    .unwrap();
    let how = Stored {
        fetched: None,
        exact: true,
        origin: "fetch",
    };
    put(&home, url, &String::from_utf8_lossy(ANUBIS), &how, &rec).unwrap();
    let net = Answers(vec![(url, Ok(("text/html", ANUBIS)))]);
    let mut pages = CachedPages::new(
        Inner::Pages(Pages::new(None, Box::new(net))),
        &home,
        false,
        false,
        &d,
        &rec,
    );
    let got = pages.get(url).unwrap();
    assert_eq!(
        (
            got.text.as_str(),
            got.archived.as_deref(),
            got.cached.is_none(),
            got.live
        ),
        ("the passage verbatim", Some("2026-10-02"), true, true)
    );
    let none = CachedPages::new(Inner::NotCached, &home, false, false, &d, &rec)
        .get(url)
        .unwrap();
    assert_eq!(
        (none.text.as_str(), none.archived.as_deref()),
        ("the passage verbatim", Some("2026-10-02"))
    );
    let mut bare_cache = CachedPages::new(Inner::NotCached, &home, false, false, &d, &rec);
    std::fs::remove_dir_all(d.join("research/archive")).unwrap();
    let challenged = bare_cache.get(url).unwrap();
    assert!(
        challenged.state == "UNFETCHABLE"
            && challenged
                .why
                .starts_with("the page cache holds a bot-check page")
    );
    let bare = Answers(vec![("https://k.org/x", Ok(("text/html", ANUBIS)))]);
    let mut no_archive = CachedPages::new(
        Inner::Pages(Pages::new(None, Box::new(bare))),
        &d.join("home2"),
        false,
        false,
        &d,
        &rec,
    );
    let refused = no_archive.get("https://k.org/x").unwrap();
    assert!(refused.state == "UNFETCHABLE" && refused.why.starts_with("a bot-check page"));
    assert!(cached(&d.join("home2"), "https://k.org/x", 7.0, false)
        .unwrap()
        .is_none());
}
