// The container's one embedder: `l7r-embed host` holds the model and answers every tree's searches in turn over a socket.
//
// WHY: a loaded model holds 1.13 GB for a question and 1.34 GB for a batch of eight, so a copy for each search could take the container
// over its memory cap, and a lock around the whole search would hold every tree up behind one tree's compile.
//
// THE SOCKET IS A LINUX ABSTRACT ONE: its name belongs to the container (its network namespace), one process alone can hold it, and it
// is free the moment that process is gone - so the name is also the lock on the model, with no lock file and no stale socket to clear.
// It is taken BEFORE the model loads: a second host started meanwhile ends at once, having loaded nothing, and a search that connects
// waits in the socket's queue for the load.
//
// THE NAME ([`name`]) holds a hash of the options and of this crate's own sources: trees on the same code share a server, and a tree
// whose embedder was edited is never answered by another code's vectors.
//
// ONE MODEL ACROSS EVERY CODE: a server holds one of the machine's places ([`crate::places`]) from before the load until its model is
// dropped, so servers of different code take turns. One that waits loads nothing, its callers in its queue; the holder, seeing it wait
// ([`crate::places::wanted`]), ends after `YIELD` without a caller of its own in place of its idle time.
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

use crate::places::{self, Wait};
use crate::room::{self, Room};
use crate::{Network, Options};

// How long a caller may take to send its request, or to take its answer in, before the next has its turn: a GUESS knob (a request is a
// few kilobytes, sent at once by a caller that already holds it).
// PROCESS: GUESS
const QUIET: Duration = Duration::from_secs(10);

// How often an idle host looks for a caller.
// PROCESS: GUESS
const LOOK: Duration = Duration::from_millis(20);

// How long a server goes on waiting for a caller where another server waits for its place, or where no caller has had an answer from it
// yet: a GUESS knob, longer than the pause between two batches of one build, so that a build does not lose the model at each. The second
// case is a search killed as its server waited for a place: nobody wants that model any more, and it is let go without its idle time.
// PROCESS: MEMORY_BOUGHT_WITH_TIME.search_model_one
const YIELD: Duration = Duration::from_secs(2);

// What the vectors and the protocol are made by: a server answers only callers built from the same.
const CODE: [&str; 10] = [
    include_str!("../Cargo.toml"),
    include_str!("host.rs"),
    include_str!("lib.rs"),
    include_str!("model.rs"),
    include_str!("paths.rs"),
    include_str!("places.rs"),
    include_str!("pool.rs"),
    include_str!("room.rs"),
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

// Holds `o`'s name, waits for one of the places `var` names and then for room in memory (`say` prints each wait), loads the model with
// `load` and answers until no caller has come for `o.idle` seconds, or for `YIELD`. Where another process holds the name already it ends at once, `load` never called.
//
// # Errors
// The name could not be taken for another reason, or `load`'s own.
// PROCESS: MEMORY_BOUGHT_WITH_TIME.search_model_one, MEMORY_BOUGHT_WITH_TIME.search_model_room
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
    // asked last, so that what it reads is the memory the load meets
    if let Some(room) = Room::of(var) {
        room::wait_for(&room, &Wait::saying(say));
    }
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
            // the name is let go before the model's memory, so only a caller who came since the last look is turned away
            drop(callers);
            return Ok(());
        }
        std::thread::sleep(LOOK);
    }
}

#[cfg(test)]
mod tests;
