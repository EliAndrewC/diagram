// `l7r-embed serve`'s way to the container's one server ([`crate::host`]): each batch of texts sent on its own connection, the server
// started where none answers. It holds no model, so any number of searches run at once.

use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::serve::Vectors;
use crate::{host, room, Options};

// How long a started server may take to hold its name (it does before it loads the model): a GUESS knob, long for a machine in swap.
// PROCESS: GUESS
const START: Duration = Duration::from_secs(60);

// How often a caller looks whether the server it started is there.
// PROCESS: GUESS
const LOOK: Duration = Duration::from_millis(20);

// A CLEAN START: every file but the standard three closed, then the server in bash's place. WHY: a search runs under wrappers that hold
// `flock`s on files their children inherit (a build slot's, `flock <file> make research-search`'s), and make's own pipes; a server that
// outlives the search would hold each of them until it went idle.
const CLEAN: &str = r#"for f in /proc/self/fd/*; do f=${f##*/}; [ "$f" -le 2 ] || eval "exec $f>&-"; done; exec "$@""#;

// The command that starts `o`'s server from the program `exe`: a process group of its own, in no tree, its words on a pipe.
#[must_use]
pub fn command(exe: &Path, o: &Options) -> Command {
    // the container's own memory is what the server asks for room, or that of the cgroup named in its place
    let cgroup = std::env::var_os(room::CGROUP).unwrap_or_else(|| "/sys/fs/cgroup".into());
    let mut c = Command::new("bash");
    c.args(["-c", CLEAN, "l7r-embed"])
        .arg(exe)
        .arg("host")
        .arg("--model-dir")
        .arg(&o.model_dir)
        .arg("--runtime")
        .arg(&o.runtime)
        .args(["--threads", &o.threads.to_string()])
        .args(["--batch", &o.batch.to_string()])
        .args(["--idle", &o.idle.to_string()])
        .env(
            "L7R_EMBED_FROM",
            std::env::current_dir().unwrap_or_default(),
        )
        .env(room::CGROUP, cgroup)
        .current_dir("/")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .process_group(0);
    c
}

// The server this caller started: its process, and the thread that says its words as they come (a wait for a place, its failure), so that
// it never waits on a full pipe either.
struct Started {
    child: Child,
    words: JoinHandle<()>,
}

// What a caller is told of a server gone with its request.
const GONE: &str = "the shared server stopped before it answered - most likely killed at the container's memory cap; it is not started \
                    again for this search: run it again once memory is free";

// Why a request got no answer: the server's own refusal, or a server gone before it answered.
enum Lost {
    Refused(String),
    Gone,
}

pub struct Relay<'a> {
    o: &'a Options,
    start: &'a dyn Fn() -> Command,
    say: fn(&str),
    started: Option<Started>,
    wait: Duration,
}

impl<'a> Relay<'a> {
    // A relay to `o`'s server, which `start`'s command starts where none answers, the server's words said by `say`.
    #[must_use]
    pub fn new(o: &'a Options, start: &'a dyn Fn() -> Command, say: fn(&str)) -> Self {
        Self {
            o,
            start,
            say,
            started: None,
            wait: START,
        }
    }

    fn spawn(&mut self) -> Result<(), String> {
        let mut child = (self.start)()
            .spawn()
            .map_err(|e| format!("the server could not be started: {e}"))?;
        let pipe = child.stderr.take();
        let say = self.say;
        let words = std::thread::spawn(move || {
            let lines = pipe.map(|p| BufReader::new(p).lines().map_while(Result::ok));
            lines.into_iter().flatten().for_each(|l| say(&l));
        });
        self.started = Some(Started { child, words });
        Ok(())
    }

    // The started server's failure where it ended in one, a signal included, its words all said. One that ended well found another
    // holding the name, or went idle.
    fn failed(&mut self) -> Result<(), String> {
        let Some(mut s) = self.started.take() else {
            return Ok(());
        };
        match s.child.try_wait() {
            Ok(None) => self.started = Some(s),
            Ok(Some(st)) if !st.success() => {
                let _ = s.words.join();
                return Err(match st.code() {
                    Some(_) => format!("the server ended ({st}; its own words are above)"),
                    None => format!("{GONE} ({st})"),
                });
            }
            _ => {}
        }
        Ok(())
    }

    // A connection to the server, started where none answers.
    fn up(&mut self) -> Result<UnixStream, String> {
        let from = Instant::now();
        while from.elapsed() < self.wait {
            if let Ok(s) = host::connect(self.o) {
                return Ok(s);
            }
            self.failed()?;
            if self.started.is_none() {
                self.spawn()?;
            }
            std::thread::sleep(LOOK);
        }
        Err(format!("no server answered in {} s", self.wait.as_secs()))
    }

    // One batch asked, its server started at need.
    //
    // A SERVER GONE BEFORE IT ANSWERED IS NOT STARTED AGAIN: it is most likely one the memory guard killed at the container's cap, and a
    // second start at the same size would be killed too. The search ends saying so.
    fn batch(&mut self, texts: &[String]) -> Vectors {
        let to = self.up()?;
        let line = serde_json::to_string(texts).unwrap_or_default() + "\n";
        match exchange(&to, &line) {
            Ok(v) => Ok(v),
            Err(Lost::Refused(e)) => Err(e),
            Err(Lost::Gone) => {
                // its process ends a moment after its socket, and its words with it
                std::thread::sleep(LOOK * 5);
                self.failed()?;
                Err(GONE.to_owned())
            }
        }
    }

    // The vectors of `texts`, a connection a batch, so the searches of other trees take their turns between them; no texts are asked too,
    // which is how a caller waits for the model.
    //
    // # Errors
    // The server could not start, or refused the texts.
    pub fn ask(&mut self, texts: &[String]) -> Vectors {
        let (mut out, mut dim) = self.batch(&texts[..texts.len().min(self.o.batch)])?;
        for chunk in texts.chunks(self.o.batch).skip(1) {
            let (rows, d) = self.batch(chunk)?;
            out.extend(rows);
            dim = d;
        }
        Ok((out, dim))
    }
}

// `line` sent on `to` and its answer read.
fn exchange(mut to: &UnixStream, line: &str) -> Result<(Vec<f32>, usize), Lost> {
    // a write to a server already gone is let through: the read then says so
    let _ = to.write_all(line.as_bytes());
    let mut from = BufReader::new(to);
    let mut head = String::new();
    let _ = from.read_line(&mut head);
    if let Some(e) = head.strip_prefix("err ") {
        return Err(Lost::Refused(e.trim_end().to_owned()));
    }
    let size = |n: usize| head.split_whitespace().nth(n)?.parse::<usize>().ok();
    let (rows, dim) = size(1).zip(size(2)).ok_or(Lost::Gone)?;
    let mut bytes = vec![0_u8; rows * dim * 4];
    from.read_exact(&mut bytes).map_err(|_| Lost::Gone)?;
    let floats = bytes.chunks_exact(4);
    Ok((
        floats
            .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect(),
        dim,
    ))
}

#[cfg(test)]
mod tests;
