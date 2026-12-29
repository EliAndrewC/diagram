// The embedder as the gate reaches it: `l7r-embed serve` (`rust/embed/`) run as a program through `scripts/gates/karo-gate.sh embed`, so
// that the gate never compiles ONNX Runtime's bindings. One process serves a build or a search. It is started at the first texts there are
// to embed, so an update with nothing new, or a search by terms alone, starts none.
//
// That process holds no model itself: it relays to a server that every tree with the same embedder code shares, so their searches run side
// by side on one model, answered in turn, with no lock around them. A server of other code waits for a place (`rust/embed/src/places.rs`).
//
// The protocol is the embedder's (`rust/embed/src/serve.rs`): a request is a JSON array of texts on one line; the answer is
// `ok <rows> <dim>` and the vectors as little-endian float32, or `err <message>`.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use crate::{Error, Result};

// What turns texts into vectors: the program, or a test's stand-in.
pub trait Embed {
    // One vector per text, in order.
    //
    // # Errors
    // The embedder could not start or refused the texts.
    fn embed(&mut self, texts: &[String]) -> Result<Vec<Vec<f32>>>;
}

struct Running {
    child: Child,
    to: ChildStdin,
    from: BufReader<ChildStdout>,
}

// `karo-gate.sh embed serve --cache <cache>`, started on first use.
pub struct Program {
    launcher: PathBuf,
    cache: PathBuf,
    // How many embedders may hold a model at once on this machine (the knob `embed-places`), handed on by the environment:
    // `rust/embed/src/places.rs` says why not by an option.
    places: usize,
    running: Option<Running>,
}

impl Program {
    #[must_use]
    pub fn new(launcher: &Path, cache: &Path, places: usize) -> Self {
        Self {
            launcher: launcher.to_path_buf(),
            cache: cache.to_path_buf(),
            places,
            running: None,
        }
    }

    fn spawn(&self) -> Result<Running> {
        let mut child = Command::new(&self.launcher)
            .args(["embed", "serve", "--cache"])
            .arg(&self.cache)
            .env("L7R_EMBED_PLACES", self.places.to_string())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| {
                Error(format!(
                    "the embedder could not start ({}): {e}",
                    self.launcher.display()
                ))
            })?;
        // both pipes were asked for, so both are there; the `ok_or` is eager because a closure would be a line no test can reach
        let (to, out) = child
            .stdin
            .take()
            .zip(child.stdout.take())
            .ok_or(Error(String::new()))?;
        let mut from = BufReader::new(out);
        let mut ready = String::new();
        let _ = from.read_line(&mut ready);
        if ready != "ready\n" {
            drop(to);
            let status = child.wait().map(|s| s.to_string()).unwrap_or_default();
            return Err(Error(format!(
                "the embedder did not start ({status}; its own words are above)"
            )));
        }
        Ok(Running { child, to, from })
    }

    fn start(&mut self) -> Result<&mut Running> {
        let running = match self.running.take() {
            Some(r) => r,
            None => self.spawn()?,
        };
        Ok(self.running.insert(running))
    }
}

// One answer: `rows` vectors of `dim` read from `from` after its `ok` line.
fn answer(from: &mut dyn BufRead) -> Result<Vec<Vec<f32>>> {
    let mut head = String::new();
    // an embedder that went away has ended its output: this says so, where parsing it as an answer would report an empty one
    if from.read_line(&mut head).unwrap_or(0) == 0 {
        return Err(Error("the embedder stopped before it answered".to_owned()));
    }
    let words: Vec<&str> = head.trim_end().splitn(3, ' ').collect();
    let (rows, dim) = match words.as_slice() {
        ["ok", rows, dim] => (
            rows.parse::<usize>().unwrap_or(0),
            dim.parse::<usize>().unwrap_or(0),
        ),
        ["err", ..] => {
            return Err(Error(format!(
                "the embedder refused: {}",
                &head[4..].trim_end()
            )))
        }
        _ => {
            return Err(Error(format!(
                "the embedder answered {:?}",
                head.trim_end()
            )))
        }
    };
    let mut bytes = vec![0u8; rows * dim * 4];
    from.read_exact(&mut bytes)
        .map_err(|e| Error(format!("the embedder's vectors were cut short: {e}")))?;
    Ok(bytes
        .chunks(dim * 4)
        .map(|row| {
            row.chunks(4)
                .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
                .collect()
        })
        .collect())
}

impl Embed for Program {
    fn embed(&mut self, texts: &[String]) -> Result<Vec<Vec<f32>>> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }
        let running = self.start()?;
        let line = serde_json::to_string(texts).unwrap_or_default();
        let to = &mut running.to;
        // whether the write or the read meets a stopped embedder first is a race, so the write's failure is let through: `answer` then
        // reads the ended output and says that it stopped
        let _ = writeln!(to, "{line}").and_then(|()| to.flush());
        // the model can take seconds, so this process's freed memory is given back before the wait
        karo_os::arena::settle();
        let got = answer(&mut running.from)?;
        if got.len() != texts.len() {
            return Err(Error(format!(
                "the embedder gave {} vectors for {} texts",
                got.len(),
                texts.len()
            )));
        }
        Ok(got)
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        if let Some(Running { mut child, to, .. }) = self.running.take() {
            drop(to);
            let _ = child.wait();
        }
    }
}

#[cfg(test)]
mod tests;
