// The container's one embedder (502 T27): `l7r-embed host` holds the model and answers every tree's searches in turn over a socket.
//
// WHY: each `l7r-embed serve` loaded its own copy, 1.13 GB for a question and 1.34 GB for a batch of eight (measured 2026-12-22), so two
// searches at once could take the container over its memory cap (memguard killed a copy on 12-21 and on 12-22), and a lock around the
// whole search held every tree up behind one tree's compile (1,260 s on 12-22).
//
// THE SOCKET IS A LINUX ABSTRACT ONE: its name belongs to the container (its network namespace), one process alone can hold it, and it
// is free the moment that process is gone - so the name is also the lock on the model, with no lock file and no stale socket to clear.
// It is taken BEFORE the model loads: a second host started meanwhile ends at once, having loaded nothing, and a search that connects
// waits in the socket's queue for the load.
//
// THE NAME ([`name`]) holds a hash of the options and of this crate's own sources: trees on the same code share a server, and a tree
// whose embedder was edited is never answered by another code's vectors.
//
// ONE MODEL ACROSS EVERY CODE: a server holds one of the machine's places ([`crate::places`], 501 T97) from before the load until its
// model is dropped, so servers of different code take turns. One that waits loads nothing, its callers in its queue; the holder, seeing
// it wait ([`crate::places::wanted`]), ends after `YIELD` without a caller of its own in place of its idle time.
//
// ONE REQUEST A CONNECTION, one connection at a time in the order they came: a request is at most one batch ([`crate::relay`]), so an
// index build of thousands of passages lets a search in between its batches. A caller that connects and goes quiet is dropped after
// `QUIET`.

use std::hash::{Hash, Hasher};
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::os::linux::net::SocketAddrExt;
use std::os::unix::net::{SocketAddr, UnixListener, UnixStream};
use std::time::{Duration, Instant};

use tokenizers::Tokenizer;

use crate::{places, Network, Options};

// How long a caller may take to send its request, or to take its answer in, before the next has its turn: a GUESS knob (a request is a
// few kilobytes, sent at once by a caller that already holds it).
// PROCESS: GUESS
const QUIET: Duration = Duration::from_secs(10);

// How often an idle host looks for a caller.
// PROCESS: GUESS
const LOOK: Duration = Duration::from_millis(20);

// How long a server another waits for, or one no caller has had an answer from yet, still waits for its callers: a GUESS knob, longer than
// the pause between two batches of one build, so that a build does not lose the model at each. The second case is a search killed as its
// server waited for a place: the model it no longer wants is let go at once.
// PROCESS: GUESS
const YIELD: Duration = Duration::from_secs(2);

// What the vectors and the protocol are made by: a server answers only callers built from the same.
const CODE: [&str; 9] = [
    include_str!("../Cargo.toml"),
    include_str!("host.rs"),
    include_str!("lib.rs"),
    include_str!("model.rs"),
    include_str!("paths.rs"),
    include_str!("places.rs"),
    include_str!("pool.rs"),
    include_str!("serve.rs"),
    include_str!("tok.rs"),
];

// The socket's name for `o`.
#[must_use]
pub fn name(o: &Options) -> String {
    let mut h = std::hash::DefaultHasher::new();
    (CODE, o).hash(&mut h);
    format!("l7r-embed-{:016x}", h.finish())
}

// A connection to `o`'s server.
//
// # Errors
// No server holds the name.
pub fn connect(o: &Options) -> std::io::Result<UnixStream> {
    UnixStream::connect_addr(&SocketAddr::from_abstract_name(name(o))?)
}

// One caller's request answered, true where the caller took the answer. One gone, or quiet past `QUIET`, is let go.
fn turn(t: &Tokenizer, net: &mut dyn Network, batch: usize, mut to: &UnixStream) -> bool {
    let _ = to.set_read_timeout(Some(QUIET));
    let _ = to.set_write_timeout(Some(QUIET));
    let mut line = String::new();
    if BufReader::new(to).read_line(&mut line).unwrap_or(0) == 0 {
        return false;
    }
    let said = crate::serve::answer(&line, &mut |texts| {
        crate::serve::embed(t, net, texts, batch)
    });
    to.write_all(&said).is_ok()
}

// The abstract socket `name` taken, its looks never waiting; none where another process holds it.
fn take(name: &str) -> Result<Option<UnixListener>, String> {
    let bound = SocketAddr::from_abstract_name(name).and_then(|a| UnixListener::bind_addr(&a));
    match bound {
        Err(e) if e.kind() == ErrorKind::AddrInUse => Ok(None),
        l => l
            .and_then(|l| l.set_nonblocking(true).map(|()| Some(l)))
            .map_err(|e| format!("the server's socket: {e}")),
    }
}

// Holds `o`'s name, waits for one of the places `var` names (`say` prints the wait), loads the model with `load` and answers until no
// caller has come for `o.idle` seconds, or for `YIELD`. Where another process holds the name already it ends at once, `load` never called.
//
// # Errors
// The name could not be taken for another reason, or `load`'s own.
pub fn host(
    o: &Options,
    var: &dyn Fn(&str) -> String,
    say: &dyn Fn(&str),
    load: &dyn Fn() -> Result<(Tokenizer, Box<dyn Network>), String>,
) -> Result<(), String> {
    let Some(callers) = take(&name(o))? else {
        return Ok(());
    };
    // taken before the model is loaded, and let go after it is dropped
    let _place = places::held(var, say);
    let (t, mut net) = load()?;
    let idle = Duration::from_secs(o.idle);
    let mut last = Instant::now();
    let mut served = false;
    loop {
        if let Ok((to, _)) = callers.accept() {
            served |= turn(&t, net.as_mut(), o.batch, &to);
            last = Instant::now();
            continue;
        }
        let wait = if served && !places::wanted(var) {
            idle
        } else {
            idle.min(YIELD)
        };
        if last.elapsed() >= wait {
            // its name let go in the moment after the last look, before the model's memory: only a caller who came within that moment is
            // turned away
            drop(callers);
            return Ok(());
        }
        std::thread::sleep(LOOK);
    }
}

#[cfg(test)]
mod tests;
