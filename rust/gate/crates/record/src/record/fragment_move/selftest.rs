// The move's self-test, on a scratch repository: its questions are not the record's.

use std::path::Path;

use super::super::{read_text, reply};
use super::{git_ok, relocate, save, QUESTIONS, RECORD};
use crate::Reply;

fn holds(path: &Path, needle: &str) -> bool {
    read_text(path).is_ok_and(|t| t.contains(needle))
}

pub(super) fn ensure(ok: bool, what: &str) -> Result<(), String> {
    if ok {
        Ok(())
    } else {
        Err(format!("selftest failed: {what}"))
    }
}

fn refuses(got: Result<Vec<String>, String>, why: &str) -> bool {
    got.is_err_and(|e| e.contains(why))
}

fn put(root: &Path, rel: &str, text: &str) -> Result<(), String> {
    save(&root.join(rel), text)
}

const Q0120: &str = "research/questions/0120-ponds.html";
const Q0125: &str = "research/questions/0125-reservoir-ponds.html";

// The move on a scratch repository: every refusal, then a move with all it carries, then a drawing-only question.
fn selftest_in(root: &Path) -> Result<(), String> {
    seed(root)?;
    refusals(root)?;
    carried(root)
}

pub(super) fn seed(root: &Path) -> Result<(), String> {
    let q = root.join(RECORD).join(QUESTIONS);
    std::fs::create_dir_all(&q).map_err(|e| e.to_string())?;
    put(root, Q0120, "<h2 id=\"ponds\">Ponds</h2><p>see <a href=\"#ponds\">here</a> <a href=\"0120-ponds.drawing.html\">drawn</a></p>")?;
    put(
        root,
        "research/questions/0120-ponds.notes.html",
        "<li data-note=\"k\">n</li>",
    )?;
    put(
        root,
        "research/questions/0120-ponds.drawing.html",
        "<h2 id=\"drawn-ponds\">Drawn</h2><a href=\"0120-ponds.html#ponds\">p</a>",
    )?;
    put(
        root,
        "research/questions/0121-more.drawing.html",
        "<h2 id=\"more\">M</h2>\n<!-- about: 0120-ponds -->",
    )?;
    put(root, "research/questions/0130-x.html", "<h2 id=\"x\">X</h2><a href=\"0120-ponds.html#ponds\">ponds</a> <a href=\"0120-ponds.html#other\">o</a>")?;
    put(
        root,
        "research/questions/0140-alone.drawing.html",
        "<h2 id=\"alone\">A</h2>",
    )?;
    put(
        root,
        "research/confusables.json",
        r#"[{"a": "0120-ponds.html#ponds", "b": "0130-x.html#x"}]"#,
    )?;
    put(
        root,
        "research/moved-303.json",
        r#"{"files": {"water/120-ponds.html": "questions/0120-ponds.html"}}"#,
    )?;
    put(root, "code.py", "# research/questions/0120-ponds.html says so; notes at research/questions/0120-ponds.notes.html\n")?;
    git_ok(root, &["init", "-q"])?;
    git_ok(root, &["add", "-A"])?;
    Ok(())
}

fn refusals(root: &Path) -> Result<(), String> {
    let cases = [
        (
            "research/questions/0999-gone.html",
            "research/questions/0998-x.html",
            "not a question's page",
        ),
        (Q0120, "research/questions/ponds.html", "is named"),
        (
            Q0120,
            "research/questions/0130-ponds.html",
            "already 0130-x.html",
        ),
        (
            "research/questions/0120-ponds.drawing.html",
            "research/questions/0120-p.drawing.html",
            "moves with it",
        ),
        (Q0120, Q0120, "the same name"),
    ];
    for (from, to, why) in cases {
        ensure(refuses(relocate(root, from, to), why), why)?;
    }
    Ok(())
}

fn carried(root: &Path) -> Result<(), String> {
    let q = root.join(RECORD).join(QUESTIONS);
    let changed = relocate(root, Q0120, Q0125)?;
    for file in [
        "0125-reservoir-ponds.html",
        "0125-reservoir-ponds.notes.html",
        "0125-reservoir-ponds.drawing.html",
    ] {
        ensure(q.join(file).is_file(), file)?;
    }
    let page = q.join("0125-reservoir-ponds.html");
    ensure(holds(&page, "<h2 id=\"reservoir-ponds\">"), "the heading")?;
    ensure(
        holds(&page, "href=\"#reservoir-ponds\""),
        "the page's own link",
    )?;
    ensure(
        holds(&page, "href=\"0125-reservoir-ponds.drawing.html\""),
        "the link to its drawing",
    )?;
    ensure(
        holds(
            &q.join("0125-reservoir-ponds.drawing.html"),
            "href=\"0125-reservoir-ponds.html#reservoir-ponds\"",
        ),
        "the drawing's link",
    )?;
    ensure(
        holds(
            &q.join("0121-more.drawing.html"),
            "<!-- about: 0125-reservoir-ponds -->",
        ),
        "the about marker",
    )?;
    let x = q.join("0130-x.html");
    ensure(
        holds(&x, "href=\"0125-reservoir-ponds.html#reservoir-ponds\""),
        "another page's link",
    )?;
    ensure(
        holds(&x, "href=\"0125-reservoir-ponds.html#other\""),
        "an anchor that is not the heading",
    )?;
    ensure(
        holds(
            &root.join("research/confusables.json"),
            "0125-reservoir-ponds.html#reservoir-ponds",
        ),
        "the confusables",
    )?;
    ensure(
        holds(
            &root.join("research/moved-303.json"),
            "questions/0125-reservoir-ponds.html",
        ),
        "the mapping",
    )?;
    let code = root.join("code.py");
    ensure(
        holds(&code, "research/questions/0125-reservoir-ponds.html"),
        "the tracked pointer",
    )?;
    ensure(
        holds(&code, "research/questions/0125-reservoir-ponds.notes.html"),
        "the tracked notes pointer",
    )?;
    ensure(changed.iter().any(|c| c == "code.py"), "code.py reported")?;
    relocate(
        root,
        "research/questions/0140-alone.drawing.html",
        "research/questions/0140-on-its-own.drawing.html",
    )?;
    ensure(
        holds(
            &q.join("0140-on-its-own.drawing.html"),
            "<h2 id=\"on-its-own\">",
        ),
        "a drawing-only question's slug is its heading",
    )
}

pub(super) fn selftest_reply(got: Result<(), String>) -> Reply {
    match got {
        Ok(()) => reply("fragment-move selftest ok\n".to_owned(), String::new(), 0),
        Err(why) => reply(String::new(), format!("fragment-move: {why}\n"), 1),
    }
}

pub(super) fn selftest() -> Reply {
    let dir = crate::checks::scratch("fragment-move-selftest");
    let got = selftest_in(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    selftest_reply(got)
}
