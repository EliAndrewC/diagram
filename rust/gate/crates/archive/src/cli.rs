// `karo-gate record archive <command>`, which the Makefile's recipes run:
//
// - `url <u> [--key K] [--file F]`: archives one URL now (`make archive URL=`), from the file a session downloaded where the site does not
//   serve it. `make reserve` calls [`archive_one`] itself.
// - `backfill [--workers N] [--kept TABLE]`: archives every cited URL still owed a copy, and can be stopped and run again (`make
//   archive-sources`); the table names page pictures downloaded already (`viewer.rs`, `kept_pictures`).
// - `report`: the coverage table; fetches nothing (`make archive-sources REPORT=1`).
// - `gm-copies`: copies the GM's matched files in and names them in their rows (`make archive-sources GM=1`).
//
// and, in [`crate::ops`]:
//
// - `inbox [--match F=K ...] [--none F ...]`: archives the GM's downloads, then removes them (`make archive-inbox`). `record downloads
//   ingest` calls [`inbox_cli`] itself.
// - `consulted [--limit N] [--workers N]`: archives the uncited pages that the `uncited` crate's filter kept (`make archive-sources
//   CONSULTED=1`).
// - `find [--url U] [--key K] [--terms "a|b"]`: says what the archive holds (`make archive-find`).
// - `urls <u> ...`: archives those of the pages that have no row. `make source-outcome` calls [`crate::ops::archive_urls`] itself.
// - `unheld --since <commit>`: the URLs the pages added since then that have no copy; the page runner asks it at a queue's end.
// - `relayout`: moves captures from the archive's first layout to the present one.

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::Path;

use karo_gate_core::record::args::{parse_with, Spec};
use l7r_gate_research::record::archive::{self as rec, Cited};
use serde_json::Value;

use crate::backfill::backfill;
use crate::fetch::{session_file, Client, Fetched};
use crate::manifest::{archive_from, report, sync_gm_copies};
use crate::store::Archive;
use crate::{Error, Reply, Result};

pub mod ops;

fn reply(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

// The reply for an error: what was printed before it, and its one line on stderr.
#[must_use]
pub fn raised(stdout: String, e: &Error) -> Reply {
    reply(stdout, format!("{e}\n"), 1)
}

// The reply for arguments that do not parse: exit 2 and one line on stderr.
fn usage(said: &str) -> Reply {
    reply(
        String::new(),
        format!("karo-gate record archive: error: {said}\n"),
        2,
    )
}

// # Errors
// It could not start.
#[cfg(not(test))]
pub fn start_browser(root: &Path) -> Result<Box<dyn Client>> {
    crate::client::Process::start(root).map(|p| Box::new(p) as Box<dyn Client>)
}

// Archives one URL now, prints its outcome on `out`, and records the attempt on the attempts log. `key` names a registry entry that is
// not written yet, and so is not found among those that cite the URL.
//
// # Errors
// The record, the browser, the capture, or the attempts log.
pub fn archive_one(
    root: &Path,
    url: &str,
    key: &str,
    start: &dyn Fn(&Path) -> Result<Box<dyn Client>>,
    store: &dyn Fn(&Path) -> Archive,
    out: &mut String,
) -> Result<()> {
    archive_one_from(root, url, key, None, (start, store), out)
}

// [`archive_one`] with the file a session downloaded of the page, and the browser's start and the working copy as one.
fn archive_one_from(
    root: &Path,
    url: &str,
    key: &str,
    file: Option<&Fetched>,
    (start, store): (
        &dyn Fn(&Path) -> Result<Box<dyn Client>>,
        &dyn Fn(&Path) -> Archive,
    ),
    out: &mut String,
) -> Result<()> {
    let research = root.join("research");
    let cleaned = rec::clean(url);
    let mut who: Cited = rec::cited(&research)?
        .into_iter()
        .find(|(u, _)| *u == cleaned)
        .map(|(_, c)| c)
        .unwrap_or_default();
    if !key.is_empty() && !who.keys.iter().any(|k| k == key) {
        who.keys.insert(0, key.to_owned());
    }
    let row = {
        let mut client = start(root)?;
        archive_from(root, url, &who, client.as_mut(), &store(root), true, file)?
    };
    let sought = format!(
        "archived{} (make archive)",
        if key.is_empty() {
            String::new()
        } else {
            format!(" for {key}")
        }
    );
    let more = karo_maps_record::attempts::More {
        key,
        route: "archive",
        ..karo_maps_record::attempts::More::default()
    };
    // PROCESS: PAGE_FETCH_CHECKED_FIRST.every_read_recorded
    karo_maps_record::attempts::add(root, url, "unknown", &sought, "unknown", &more, &research)?;
    let text = |k: &str| {
        row.get(k)
            .map_or_else(String::new, karo_text::pyjson::py_str)
    };
    let reason = text("reason");
    let _ = write!(out, "archive: {} - {url}", text("outcome"));
    if !reason.is_empty() {
        let _ = write!(out, " ({reason})");
    }
    if row.get("path").is_some_and(karo_text::pyjson::truthy) {
        let _ = write!(out, "\n  {}", rec::copy_link(&Value::Object(row)));
    }
    out.push('\n');
    Ok(())
}

// Prints a line at once, so that a backfill of hours shows how far it is.
pub fn print_now(line: &str) {
    let mut o = std::io::stdout().lock();
    let _ = writeln!(o, "{line}");
    let _ = o.flush();
}

// The real working copy, with git given the token for the push.
#[cfg(not(test))]
#[must_use]
pub fn production_store(root: &Path) -> Archive {
    Archive::new(
        &crate::manifest::home_of(root),
        Some(crate::store::git_env(&crate::store::token(root))),
    )
}

// What the commands reach outside the repository: the working copy, the browser, and where a lane's lines go. [`cli`] gives the real
// ones and a test its stand-ins.
pub struct Reach<'a> {
    pub store: &'a dyn Fn(&Path) -> Archive,
    pub start: &'a (dyn Fn(&Path) -> Result<Box<dyn Client>> + Sync),
    pub say: &'a (dyn Fn(&str) + Sync),
}

// `karo-gate record archive <command>` for the repository `cwd` is in, with the real working copy and browser. This crate's tests use
// [`cli_with`].
#[cfg(not(test))]
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    let reach = Reach {
        store: &production_store,
        start: &start_browser,
        say: &print_now,
    };
    cli_with(args, cwd, &reach)
}

// `record archive inbox <args>` for `record downloads ingest`. The `record` crate hands it over as a callback, because this crate depends
// on `downloads` and so `downloads` cannot depend on this one.
#[cfg(not(test))]
#[must_use]
pub fn inbox_cli(root: &Path, args: &[String]) -> Reply {
    let mut all = vec!["inbox".to_owned()];
    all.extend_from_slice(args);
    cli(&all, root)
}

// [`cli`] with what it reaches given by the caller.
#[must_use]
pub fn cli_with(args: &[String], cwd: &Path, reach: &Reach<'_>) -> Reply {
    let root = karo_maps_record::consulted::repo_root(Some(cwd));
    let rest = args.get(1..).unwrap_or(&[]);
    let start = reach.start;
    match args.first().map(String::as_str) {
        Some("url") => {
            let p = match parse_with(rest, &[Spec::value("--key"), Spec::value("--file")], 1) {
                Ok(p) if p.positional.len() == 1 => p,
                Ok(_) => return usage("the following arguments are required: url"),
                Err(e) => return usage(&e),
            };
            let mut out = String::new();
            let url = &p.positional[0];
            let file = match p.text("--file", "") {
                "" => None,
                at => match session_file(&rec::clean(url), Path::new(at)) {
                    Ok(f) => Some(f),
                    Err(e) => return raised(out, &e),
                },
            };
            match archive_one_from(
                &root,
                url,
                p.text("--key", ""),
                file.as_ref(),
                (start, reach.store),
                &mut out,
            ) {
                Ok(()) => reply(out, String::new(), 0),
                Err(e) => raised(out, &e),
            }
        }
        Some("backfill") => {
            let p = match parse_with(rest, &[Spec::value("--workers"), Spec::value("--kept")], 0) {
                Ok(p) => p,
                Err(e) => return usage(&e),
            };
            let raw = p.text("--workers", "4");
            let Ok(workers) = raw.trim().parse::<i64>() else {
                return usage(&format!("argument --workers: invalid int value: '{raw}'"));
            };
            let mut err = String::new();
            let lanes = usize::try_from(workers.max(1)).unwrap_or(1);
            let store = (reach.store)(&root);
            let kept = match p.text("--kept", "") {
                "" => crate::viewer::Pictures::default(),
                table => match crate::viewer::kept_pictures(Path::new(table)) {
                    Ok(pictures) => pictures,
                    Err(e) => return raised(String::new(), &e),
                },
            };
            let start = |root: &Path| -> Result<Box<dyn Client>> {
                Ok(Box::new(crate::viewer::Kept {
                    inner: start(root)?,
                    pictures: std::sync::Arc::clone(&kept),
                }))
            };
            match backfill(&root, lanes, &start, reach.say, &mut err, &store) {
                Ok(code) => reply(String::new(), err, code),
                Err(e) => raised(String::new(), &e),
            }
        }
        Some("report") if rest.is_empty() => {
            let mut out = String::new();
            match report(&root, &mut out) {
                Ok(code) => reply(out, String::new(), code),
                Err(e) => raised(out, &e),
            }
        }
        Some("gm-copies") if rest.is_empty() => {
            let store = (reach.store)(&root);
            match sync_gm_copies(&root, &store) {
                Ok(n) => reply(
                    format!("archive: {n} row(s) given the GM's copies\n"),
                    String::new(),
                    0,
                ),
                Err(e) => raised(String::new(), &e),
            }
        }
        Some("report" | "gm-copies") => {
            usage(&format!("unrecognized arguments: {}", rest.join(" ")))
        }
        Some(verb @ ("inbox" | "consulted" | "find" | "urls" | "unheld" | "relayout")) => {
            ops::cli(verb, rest, &root, reach)
        }
        _ => usage(
            "argument cmd: invalid choice (choose from 'url', 'backfill', 'report', 'gm-copies', 'inbox', 'consulted', 'find', 'urls', 'unheld', 'relayout')",
        ),
    }
}

#[cfg(test)]
mod tests;
