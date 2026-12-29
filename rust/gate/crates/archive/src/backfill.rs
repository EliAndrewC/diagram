// The backfill, `make archive-sources`: every cited URL still owed a copy, archived in several lanes at once. A lane is a thread with a
// browser of its own, and all URLs of one host go to one lane, so that no cited host is asked for two things at once. The Wayback
// Machine is the exception: every lane may ask it.

use std::fmt::Write as _;
use std::path::Path;
use std::sync::{Arc, Mutex};

use l7r_gate_research::record::archive::Cited;
use serde_json::Value;

use crate::client::netloc;
use crate::fetch::Client;
use crate::manifest::{archive_url, owed, push_settled, report, LOCK_WAIT};
use crate::store::Archive;
use crate::{Error, Result};

// The backfill pushes once this many bytes are committed and unpushed. It is far under GitHub's limit of 2 GB for one push, and a run
// that is stopped leaves at most about one batch to push; its captures stay in the working copy for the next run.
pub const PUSH_EVERY: u64 = 200 * (1 << 20);
// A lane starts a fresh browser at every 25th URL, since a browser left running grows: two lanes' browsers had reached 1.8 GB, one
// renderer 0.7 GB of it, after some 600 pages, and the containers share one memory cap.
#[cfg(not(test))]
pub const RECYCLE_EVERY: usize = 25;
// Every third URL in this crate's own tests, so that a test reaches a fresh browser in a few URLs: 26 of them, a push tried after each,
// take longer than the tenth of a second a test may.
#[cfg(test)]
pub const RECYCLE_EVERY: usize = 3;

// Deals `urls` into at most `n` lanes, every URL of one host in one lane, so that the gap between two requests to a host holds.
#[must_use]
pub fn lanes(urls: &[String], n: usize) -> Vec<Vec<String>> {
    let mut by_host: Vec<(String, Vec<String>)> = Vec::new();
    for u in urls {
        let host = netloc(u);
        match by_host.iter_mut().find(|(h, _)| *h == host) {
            Some((_, v)) => v.push(u.clone()),
            None => by_host.push((host, vec![u.clone()])),
        }
    }
    by_host.sort_by_key(|(_, v)| std::cmp::Reverse(v.len()));
    let mut out: Vec<Vec<String>> = vec![Vec::new(); n.max(1)];
    for (_, host_urls) in by_host {
        if let Some(lane) = out.iter_mut().min_by_key(|l| l.len()) {
            lane.extend(host_urls);
        }
    }
    out.into_iter().filter(|l| !l.is_empty()).collect()
}

// What every lane shares: the repository, who cites each URL, how a browser is started, and where the outcome lines go.
pub struct Lane<'a> {
    pub root: &'a Path,
    pub who: &'a [(String, Cited)],
    pub start: &'a (dyn Fn(&Path) -> Result<Box<dyn Client>> + Sync),
    pub say: &'a (dyn Fn(&str) + Sync),
}

// One lane: archives each URL without pushing it, says its outcome, and pushes whenever [`PUSH_EVERY`] bytes wait. A failed push is said
// and the lane goes on. Returns the rows.
//
// # Errors
// A browser that will not start, the lock, or an error of [`archive_url`] such as a blocked URL; it ends the lane. A page that cannot
// be had is a row and no error.
pub fn lane(
    how: &Lane<'_>,
    urls: &[String],
    store: &Archive,
) -> Result<Vec<serde_json::Map<String, Value>>> {
    let mut client = (how.start)(how.root)?;
    let mut out = Vec::new();
    for (n, url) in urls.iter().enumerate() {
        if (n + 1) % RECYCLE_EVERY == 0 {
            drop(client);
            client = (how.start)(how.root)?;
        }
        let who = how
            .who
            .iter()
            .find(|(u, _)| u == url)
            .map(|(_, c)| c.clone())
            .unwrap_or_default();
        let row = archive_url(how.root, url, &who, client.as_mut(), store, false)?;
        // the row waits for the push: the line says what the fetch brought
        let outcome = row
            .get("held")
            .map_or_else(String::new, karo_text::pyjson::py_str);
        (how.say)(&format!("{outcome:26} {url}"));
        out.push(row);
        if store.unpushed() >= PUSH_EVERY {
            let _held = store.locked(LOCK_WAIT)?;
            // asked again under the lock: another lane may have pushed while this one waited for it
            let failure = (store.unpushed() >= PUSH_EVERY)
                .then(|| store.push())
                .transpose()?
                .unwrap_or_default();
            if !failure.is_empty() {
                (how.say)(&format!("push failed: {failure}"));
            }
        }
    }
    Ok(out)
}

// `make archive-sources`: what an earlier run left waiting is pushed and settled, so that it is not fetched again; then the owed URLs are
// archived in up to `workers` lanes, then a last push, the waiting rows settled and the coverage table. Where the last push fails it
// stops there with exit 1; else the exit is [`report`]'s, 1 where a cited URL still has no row.
//
// # Errors
// The first error a lane met, once every lane has ended; the record's refusal.
pub fn backfill(
    root: &Path,
    workers: usize,
    start: &(dyn Fn(&Path) -> Result<Box<dyn Client>> + Sync),
    out: &(dyn Fn(&str) + Sync),
    err: &mut String,
    store: &Archive,
) -> Result<i32> {
    {
        let _held = store.locked(LOCK_WAIT)?;
        store.ensure()?;
    }
    // a push refused here is said by the last one, which meets the same remote; the rows still waiting are owed
    push_settled(root, store)?;
    let todo = owed(root)?;
    out(&format!(
        "archive: {} cited URL(s) owed a copy, in up to {workers} lane(s)",
        todo.len()
    ));
    let who = l7r_gate_research::record::archive::cited(&root.join("research"))?;
    let mut urls: Vec<String> = todo.into_iter().map(|(u, _)| u).collect();
    urls.sort();
    let jobs = lanes(&urls, workers);
    let first_error: Arc<Mutex<Option<Error>>> = Arc::new(Mutex::new(None));
    std::thread::scope(|s| {
        for job in &jobs {
            let (who, first_error) = (&who, Arc::clone(&first_error));
            s.spawn(move || {
                let how = Lane {
                    root,
                    who,
                    start,
                    say: out,
                };
                if let Err(e) = lane(&how, job, store) {
                    if let Ok(mut f) = first_error.lock() {
                        f.get_or_insert(e);
                    }
                }
            });
        }
    });
    if let Some(e) = first_error.lock().ok().and_then(|mut f| f.take()) {
        return Err(e);
    }
    // PROCESS: CITED_PAGES_ARCHIVED.every_page
    let failure = push_settled(root, store)?;
    if !failure.is_empty() {
        let _ = writeln!(
            err,
            "archive: the final push failed - {failure}; the captures wait in {}",
            store.dir.display()
        );
        return Ok(1);
    }
    let mut table = String::new();
    let code = report(root, &mut table)?;
    out(table.trim_end_matches('\n'));
    Ok(code)
}

#[cfg(test)]
mod tests;
