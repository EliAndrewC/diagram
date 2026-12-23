// The decider over a scratch tree and a pool tree of the develop branch layout, the attempts written in process to the pool tree's log (feature 449 T145; `tests/hooks/test-blocked-fetch-hooks.sh`, replayed through the shim, runs the binary).

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{archived, clone_of, decide, fetch_of, judge, sans_heredocs, Ctx};
use l7r_base::blocked::host;
use l7r_base::session::Session;
use l7r_base::sha256;
use l7r_hooks::protocol::{Answer, Event};

const LIST: &str = r#"{"domains": [{"domain": "Bad.Example.", "reason": "machine text", "approved": {"date": "2026-10-02", "words": "block it"}}]}"#;

// The pool tree a session works in, whose attempts log the guard writes.
const B1: &str = "main/.worktrees/b1";

// The guard's tree `tree/` holding the list, and the develop branch layout from the files alone (463 T014): a main checkout
// `main/` whose `.git` is the one registry, the coordinator's entry first, and two trees under `.worktrees/` - `coordinator` and
// `b1` ([`B1`]), whose attempts log starts with `log`. Returns `b1`'s path as a `cwd`.
fn world(tag: &str, log: &str) -> (l7r_base::tempdir::Held<PathBuf>, String) {
    l7r_base::log::quiet();
    let d = l7r_base::tempdir::TempDir::new(&format!("guard-fetch-{tag}"));
    let (keep, d) = {
        let canon = d.canonicalize().unwrap();
        (d, canon)
    };
    std::fs::create_dir_all(d.join("tree/research")).unwrap();
    std::fs::write(d.join("tree/research/blocked-domains.json"), LIST).unwrap();
    let common = d.join("main/.git");
    let coordinator = d.join("main/.worktrees/coordinator");
    worktree(&common, &coordinator, "coordinator");
    worktree(&common, &d.join(B1), "b1");
    let entry = l7r_base::builder_pool::Tree {
        tree: coordinator,
        feature: String::new(),
        tasks: vec![l7r_base::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    l7r_base::builder_pool::write(&common, &[entry]).unwrap();
    std::fs::write(d.join(B1).join("research/source-attempts.jsonl"), log).unwrap();
    let tree = d.join(B1).to_string_lossy().into_owned();
    (keep.hold(d), tree)
}

// A worktree at `tree` of the repository whose common directory is `common`, as git writes one: its `.git` a FILE naming
// `common/worktrees/<id>`, whose `commondir` is `../..` (463 T014: in the new layout a tree's `.git` is never a directory).
fn worktree(common: &Path, tree: &Path, id: &str) {
    let gd = common.join("worktrees").join(id);
    std::fs::create_dir_all(&gd).unwrap();
    std::fs::create_dir_all(tree.join("research")).unwrap();
    std::fs::write(gd.join("commondir"), "../..\n").unwrap();
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", gd.display())).unwrap();
}

fn event(tool: &str, input: &Value, at: &str) -> Event {
    Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": tool, "cwd": at, "tool_input": input}),
    }
}

fn run(d: &Path, e: &Event) -> Vec<Answer> {
    let ctx = Ctx {
        here: d.to_path_buf(),
        tree: d.join("tree"),
    };
    judge(e, &Session::from_input(&e.input), &ctx)
}

fn bash(d: &Path, cmd: &str, at: &str) -> Vec<Answer> {
    run(d, &event("Bash", &json!({"command": cmd}), at))
}

fn web(d: &Path, url: &str, at: &str) -> Vec<Answer> {
    run(
        d,
        &event(
            "WebFetch",
            &json!({"url": url, "prompt": " the walls "}),
            at,
        ),
    )
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

// The attempts the tree's log holds, one JSON line each.
fn logged(d: &Path) -> Vec<Value> {
    std::fs::read_to_string(d.join(B1).join("research/source-attempts.jsonl"))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

// Asserts PAGE_FETCH_CHECKED_FIRST.blocked_fetch_refused.
// Asserts PAGE_FETCH_CHECKED_FIRST.blocked_never_stored.
#[test]
fn a_blocked_domain_is_refused_at_every_route() {
    let (d, at) = world("block", "");
    assert!(refused(&web(&d, "https://bad.example/p", &at), "BLOCKED: this WebFetch refused: https://bad.example/p is on the blocked list (blocked-domains.json: bad.example - machine text; approved 2026-10-02: block it)"));
    assert!(refused(
        &web(&d, "https://www.bad.example/p", &at),
        "blocked list"
    ));
    assert!(refused(
        &bash(&d, "curl -sL https://bad.example/x | head", &at),
        "this Bash refused"
    ));
    assert!(refused(
        &bash(&d, "wget -qO- bad.example/x", &at),
        "blocked list"
    ));
    assert!(refused(
        &bash(&d, "make source-pages URL=https://bad.example/x", &at),
        "blocked list"
    ));
    assert!(refused(
        &bash(
            &d,
            "python3 - <<'EOF'\ns = \" curl -sL https://bad.example/x\"\nEOF",
            &at
        ),
        "blocked list"
    ));
    assert!(logged(&d).is_empty());
}

// Asserts PAGE_FETCH_CHECKED_FIRST.blocked_fetch_refused.
#[test]
fn what_is_not_a_fetch_of_a_blocked_domain_passes() {
    let (d, at) = world("pass", "");
    assert!(bash(&d, "grep -rn bad.example docs/x.md", &at).is_empty());
    assert!(bash(&d, "ls -la", &at).is_empty());
    assert!(bash(&d, "curl -sL https://notbad.example/x", &at).is_empty());
    assert!(run(&d, &event("Read", &json!({"file_path": "x"}), &at)).is_empty());
    let bare = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "WebFetch"}),
    };
    assert!(run(&d, &bare).is_empty());
}

// Asserts PAGE_FETCH_CHECKED_FIRST.every_read_recorded.
// Asserts PAGE_FETCH_CHECKED_FIRST.earlier_attempts_told.
#[test]
fn a_fetch_is_recorded_and_its_earlier_attempts_come_back() {
    let before = r#"{"url": "a.org/1", "raw": "https://a.org/1", "key": "", "question": "0012", "sought": "the dike", "outcome": "not-found", "date": "2026-10-01", "feature": "312", "route": "webfetch"}"#;
    let (d, at) = world("seen", &format!("{before}\n"));
    let got = web(&d, "https://a.org/1", &at);
    assert!(
        matches!(&got[..], [Answer::Notice(t)] if t == "attempts: https://a.org/1 - 1 earlier attempt(s) (date Q question: outcome - what was sought):\n  2026-10-01 Q 0012: not-found - the dike")
    );
    let said = logged(&d);
    assert_eq!(said.len(), 2);
    assert_eq!(said[1]["sought"], "the walls");
    assert_eq!(said[1]["route"], "webfetch");
    assert_eq!(said[1]["question"], "unknown");
    let (d2, at2) = world("first", "");
    assert!(web(&d2, "https://a.org/1", &at2).is_empty());
    assert!(run(
        &d2,
        &event("WebFetch", &json!({"url": "https://a.org/2"}), &at2)
    )
    .is_empty());
    assert_eq!(logged(&d2)[1]["sought"], "(no prompt)");
    bash(&d2, "curl -sL http://a.org/p; ls", &at2);
    let last = logged(&d2).pop().unwrap();
    assert_eq!(
        (last["route"].as_str(), last["raw"].as_str()),
        (Some("bash"), Some("http://a.org/p"))
    );
}

// Asserts PAGE_FETCH_CHECKED_FIRST.every_read_recorded.
#[test]
fn what_the_guard_does_not_record() {
    let (d, at) = world("norec", "");
    bash(&d, "make source-pages URL=https://a.org/b", &at);
    bash(
        &d,
        "python3 - <<'EOF'\ns = \" curl -sL https://a.org/h\"\nEOF",
        &at,
    );
    bash(
        &d,
        "for n in 3 9; do curl -sL https://a.org/p-$n.pdf; done",
        &at,
    );
    web(&d, "https://a.org/c", &d.join("main").to_string_lossy());
    web(&d, "", &at);
    bash(&d, "wget -qO- a.org/x", &at);
    assert!(logged(&d).is_empty());
}

// Asserts ARCHIVE_READ_BEFORE_WEB.held_fetch_told.
#[test]
fn an_archived_page_is_pointed_at_the_archive() {
    let (d, at) = world("arch", "");
    let uid = sha256::hex(b"https://held.org/p&x");
    let dir = Path::new(&at).join("research/archive").join(&uid[..2]);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join(format!("{}.json", &uid[..12])),
        r#"{"path": "ab/x/20261001T000000Z"}"#,
    )
    .unwrap();
    assert!(
        matches!(&web(&d, "https://held.org/p&amp;x", &at)[..], [Answer::Notice(t)] if t.contains("make archive-find URL='https://held.org/p&amp;x'"))
    );
    assert!(archived(Path::new(&at), "https://held.org/p&x#frag"));
    assert!(archived(Path::new(&at), "https://held.org/p&x.,"));
    assert!(!archived(Path::new(&at), "https://held.org/(p)"));
}

#[test]
fn a_list_that_cannot_be_trusted_or_a_failed_read_passes() {
    let (d, at) = world("list", "");
    std::fs::write(
        Path::new(&at).join("research/source-attempts.jsonl"),
        b"\xff\n",
    )
    .unwrap();
    assert!(web(&d, "https://a.org/1", &at).is_empty());
    std::fs::remove_file(d.join("tree/research/blocked-domains.json")).unwrap();
    assert!(web(&d, "https://bad.example/1", &at).is_empty());
    std::fs::write(
        d.join("tree/research/blocked-domains.json"),
        r#"{"domains": [{"domain": "x.org", "reason": "y"}]}"#,
    )
    .unwrap();
    assert!(web(&d, "https://x.org/1", &at).is_empty());
    std::fs::write(
        d.join("tree/research/blocked-domains.json"),
        r#"{"domains": [{"domain": "", "reason": "y", "approved": {"date": "d", "words": "w"}}]}"#,
    )
    .unwrap();
    assert!(web(&d, "https://x.org/1", &at).is_empty());
    std::fs::write(d.join("tree/research/blocked-domains.json"), "{").unwrap();
    assert!(web(&d, "https://x.org/1", &at).is_empty());
    std::fs::write(d.join("tree/research/blocked-domains.json"), "{}").unwrap();
    assert!(web(&d, "https://x.org/1", &at).is_empty());
}

#[test]
fn the_small_readers() {
    assert_eq!(
        host("HTTPS://user@WWW.Bad.example:8080/p?q#f"),
        "www.bad.example"
    );
    assert_eq!(host("bad.example/x"), "bad.example");
    assert_eq!(host("http://[::1]:80/x"), "::1");
    assert_eq!(sans_heredocs("a <<EOF | b\nc\nEOF\nd"), "a \nd");
    assert_eq!(clone_of("/no/such", Path::new("/")), None);
    let call = |c: &str| fetch_of(&event("Bash", &json!({"command": c}), "/"));
    assert!(
        call("xh a.org").is_some()
            && call("python3 -m urllib a.org").is_some()
            && call("make -Cdir reserve KEY=x").is_some()
    );
    assert!(call("echo curl").is_none());
    // feature 451 T02: a fetching target read by the one make detector - a mention is none, a timed run is one
    assert!(call("echo make archive").is_none());
    assert!(call("(timeout 60 make reserve KEY=x) &").is_some());
    let e = event("Bash", &json!({"command": "ls"}), "/");
    assert!(decide(&e, &Session::from_input(&e.input)).is_empty());
}

// Asserts GUARD_MESSAGE_TERSE.list_capped.
#[test]
fn a_url_tried_many_times_says_its_first_attempt_and_the_command_for_the_rest() {
    let head = "attempts: https://a.org/1 - 40 earlier attempt(s):".to_owned();
    let verdict = "  filter verdict: KEEP".to_owned();
    let tried: Vec<String> = (1..=40)
        .map(|i| format!("  2026-10-01 Q 00{i:02}: not-found - the dike"))
        .collect();
    let said = super::attempts_said(
        "https://a.org/1",
        &[vec![head.clone(), verdict.clone()], tried.clone()].concat(),
    );
    // 451 T177 (message-check): the notice's head says what an attempt's line holds
    let shown = head.replace(
        " earlier attempt(s):",
        " earlier attempt(s) (date Q question: outcome - what was sought):",
    );
    assert_eq!(
        said,
        [
            shown.clone(),
            verdict,
            tried[0].clone(),
            "  and 39 more: `make attempts URL='https://a.org/1'`".to_owned()
        ]
        .join("\n")
    );
    let one = super::attempts_said("https://a.org/1", &[head.clone(), tried[0].clone()]);
    assert_eq!(one, [shown, tried[0].clone()].join("\n"));
    assert_eq!(super::attempts_said("https://a.org/1", &[]), "");
}

// 451 T170: a command fetching several URLs tried before says the first one's attempts and keeps every one's in a file (three
// URLs, so the cap shortens whatever the temporary tree's path, 485 T125).
// Asserts GUARD_MESSAGE_TERSE.list_capped.
#[test]
fn several_urls_tried_before_say_the_first_and_keep_the_rest() {
    let row = |n: u32| {
        format!(
            r#"{{"url": "a.org/{n}", "raw": "https://a.org/{n}", "key": "", "question": "0012", "sought": "the dike", "outcome": "not-found", "date": "2026-10-01", "feature": "312", "route": "webfetch"}}"#
        )
    };
    let (d, at) = world("several", &format!("{}\n{}\n{}\n", row(1), row(2), row(3)));
    let got = bash(
        &d,
        "curl -sL https://a.org/1 https://a.org/2 https://a.org/3",
        &at,
    );
    let first_and_kept = |t: &str| {
        let kept = t
            .split("more URL(s)' attempts: `cat ")
            .nth(1)
            .unwrap_or_default()
            .trim_end_matches('`');
        t.starts_with("attempts: https://a.org/1 - 1 earlier attempt(s) (date Q question: outcome - what was sought):")
            && !t.contains("a.org/2 -")
            && std::fs::read_to_string(kept)
                .unwrap_or_default()
                .contains("attempts: https://a.org/2 - 1 earlier attempt(s) (date Q question: outcome - what was sought):")
    };
    let said = matches!(&got[..], [Answer::Notice(t)] if first_and_kept(t));
    assert!(said, "{got:?}");
}

// 451 T170: a URL tried before and archived says both, the archive's pointer on a line of its own after the attempts.
// Asserts ARCHIVE_READ_BEFORE_WEB.held_fetch_told.
#[test]
fn a_url_tried_before_and_archived_says_its_attempts_then_the_archive() {
    let row = r#"{"url": "held.org/q", "raw": "https://held.org/q", "key": "", "question": "0012", "sought": "the dike", "outcome": "not-found", "date": "2026-10-01", "feature": "312", "route": "webfetch"}"#;
    let (d, at) = world("arch-tried", &format!("{row}\n"));
    let uid = sha256::hex(b"https://held.org/q");
    let dir = Path::new(&at).join("research/archive").join(&uid[..2]);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join(format!("{}.json", &uid[..12])),
        r#"{"path": "ab/x/20261001T000000Z"}"#,
    )
    .unwrap();
    let got = web(&d, "https://held.org/q", &at);
    let said = matches!(&got[..], [Answer::Notice(t)] if t.starts_with("attempts: https://held.org/q - 1 earlier attempt(s) (date Q question: outcome - what was sought):")
        && t.contains("\narchive: a copy of https://held.org/q is archived"));
    assert!(said, "{got:?}");
}

#[test]
fn a_tree_of_the_layout_is_the_one_a_fetch_is_recorded_in() {
    // 463 T014 (FR-008): `/diagram/.worktrees/<role>` stands in no `.clones/`; the layout resolver names it a work tree, and the
    // main checkout, which holds the common directory, stays the mirror nothing is recorded in
    let (d, _) = world("layout", "");
    let main = d.join("main");
    let (coordinator, b1) = (main.join(".worktrees/coordinator"), d.join(B1));
    std::fs::create_dir_all(coordinator.join("rust/guard")).unwrap();
    let at = |p: &Path| p.to_string_lossy().into_owned();
    assert_eq!(
        clone_of(&at(&coordinator.join("rust/guard")), &d),
        Some(coordinator.clone())
    );
    assert_eq!(clone_of(&at(&b1), &d), Some(b1.clone()));
    // the main checkout is the mirror
    assert_eq!(clone_of(&at(&main), &d), None);
    let log = |t: &Path| {
        std::fs::read_to_string(t.join("research/source-attempts.jsonl")).unwrap_or_default()
    };
    web(&d, "https://a.org/1", &at(&coordinator));
    assert_eq!(log(&coordinator).lines().count(), 1);
    web(&d, "https://a.org/1", &at(&main));
    assert!(log(&main).is_empty() && log(&b1).is_empty());
}

// THE OLD SHAPE'S ONE CASE, kept until `clone_of`'s clones-directory arm goes (476 T101; step 11's R0 removes the
// resolver's old arm first): in no develop branch layout a clone is a repository under `.clones/`, and the mirror is none - only
// the old shape reaches it, and it is that arm's only test.
#[test]
fn in_the_old_shape_a_clone_under_the_clones_directory_is_the_tree() {
    let d = l7r_base::tempdir::TempDir::new("guard-fetch-old");
    let canon = d.canonicalize().unwrap();
    let d = d.hold(canon);
    std::fs::create_dir_all(d.join("m/.git")).unwrap();
    std::fs::create_dir_all(d.join("m/.clones/c/.git")).unwrap();
    let at = |p: &str| d.join(p).to_string_lossy().into_owned();
    assert_eq!(
        clone_of(&at("m/.clones/c"), &d),
        Some(d.join("m/.clones/c"))
    );
    assert_eq!(clone_of(&at("m"), &d), None);
}

// Asserts ARCHIVE_READ_BEFORE_WEB.held_fetch_told.
#[test]
fn a_row_that_holds_no_copy_is_not_called_archived() {
    // 454 T17: the Ng 1980 scan's row said `unreachable` with no path, and the notice still said a copy was archived
    let (d, at) = world("arch-none", "");
    let row = |url: &str, body: &str| {
        let uid = sha256::hex(url.as_bytes());
        let dir = Path::new(&at).join("research/archive").join(&uid[..2]);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(format!("{}.json", &uid[..12])), body).unwrap();
    };
    row(
        "https://held.org/none",
        r#"{"outcome": "unreachable", "path": "", "gm_copies": []}"#,
    );
    row(
        "https://held.org/gm",
        r#"{"outcome": "archived-gm-copy", "path": "", "gm_copies": ["gm/x.pdf"]}"#,
    );
    row("https://held.org/junk", "not json");
    assert!(web(&d, "https://held.org/none", &at).is_empty());
    assert!(!archived(Path::new(&at), "https://held.org/none"));
    assert!(archived(Path::new(&at), "https://held.org/gm"));
    assert!(!archived(Path::new(&at), "https://held.org/junk"));
}

// 485 T125 (GUARD_MESSAGE_TERSE.list_capped, "whole where the cap saves nothing"): several URLs' attempts whose kept file's `cat`
// line is no shorter than the rest of them are said whole - a cap that does not shorten only hides a URL's attempts.
// Asserts GUARD_MESSAGE_TERSE.list_capped.
#[test]
fn several_urls_whose_cap_saves_nothing_are_said_whole() {
    let row = |u: &str| {
        format!(
            r#"{{"url": "{u}", "raw": "https://{u}", "key": "", "question": "0012", "sought": "x", "outcome": "not-found", "date": "2026-10-01", "feature": "312", "route": "webfetch"}}"#
        )
    };
    // a long tree path makes the kept file's `cat` line longer than the second URL's short block
    let tag = "cap-saves-nothing-".repeat(8);
    let (d, at) = world(&tag, &format!("{}\n{}\n", row("a.org/1"), row("b.c")));
    let got = bash(&d, "curl -sL https://a.org/1 https://b.c", &at);
    let whole = |t: &str| {
        t.contains("attempts: https://a.org/1 - ")
            && t.contains("attempts: https://b.c - ")
            && !t.contains("more URL(s)' attempts")
    };
    let said = matches!(&got[..], [Answer::Notice(t)] if whole(t));
    assert!(said, "{got:?}");
}
