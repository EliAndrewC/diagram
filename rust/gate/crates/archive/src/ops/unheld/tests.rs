// The sources a run cited and holds no copy of, on the tests' world with its repository's git held in memory.

use serde_json::json;

use super::{no_copy, unheld};
use crate::manifest::write_row;
use crate::testkit::World;

// A run that cites a source with no copy is told of it, by its key and with the command; one cited before the run, one the run archived and
// one it no longer cites are not named.
#[test]
fn a_run_is_told_the_sources_it_cited_and_holds_no_copy_of() {
    let w = World::new("unheld");
    let since = w.commit("the run's start");
    assert_eq!(unheld(&w.root, &since).unwrap(), Vec::<String>::new());
    let entry = w
        .research()
        .join("sources/010-works-cited/00000/0990-new.html");
    std::fs::write(
        &entry,
        "<h3 id=\"work-new\">New</h3>\n<p>https://n.org/none https://n.org/refused https://n.org/held</p>\n",
    )
    .unwrap();
    let row = |url: &str, outcome: &str, reason: &str| {
        let row = json!({"url": url, "outcome": outcome, "reason": reason});
        write_row(&w.root, url, &row).unwrap();
    };
    row("https://n.org/refused", "unreachable", "HTTP 406");
    row("https://n.org/held", "archived", "");
    w.commit("the run's page");
    let said = unheld(&w.root, &since).unwrap();
    assert_eq!(
        said,
        [
            "archive: https://n.org/none (work-new) has no copy - never archived: `make archive URL='https://n.org/none'`, with FILE=<the file the session downloaded> where the site refuses",
            "archive: https://n.org/refused (work-new) has no copy - unreachable, HTTP 406: `make archive URL='https://n.org/refused'`, with FILE=<the file the session downloaded> where the site refuses",
        ]
    );
    assert_eq!(
        unheld(&w.root, "nosuchcommit").unwrap_err().kind,
        "RuntimeError"
    );
}

#[test]
fn a_row_holds_a_copy_by_its_outcome() {
    for (outcome, reason, held) in [
        ("archived", "", true),
        ("archived-gm-copy", "HTTP 406", true),
        ("partial", "HTTP 403: the page cache's text is kept", true),
        ("partial", "HTTP 406", false),
        ("pending-upload", "push failed: x", false),
    ] {
        let row = json!({"outcome": outcome, "reason": reason});
        assert_eq!(no_copy(Some(&row)).is_none(), held, "{outcome} {reason}");
    }
}
