// The embedder's protocol (feature 449 T138): one request a line - a JSON array of texts - answered with `ok <rows> <dim>` and the
// vectors as little-endian float32, row after row, or `err <message>`. The gate's `semantic` crate speaks it to `l7r-embed serve` over
// the program's stdin and stdout for a build or a search; since 502 T27 `serve` holds no model and speaks it on to the container's one
// server ([`crate::host`], asked by [`crate::relay`]).
//
// A request's texts go through the network in batches of `BATCH`, in order, as `fastembed`'s `embed(texts, batch_size=8)` cut them:
// a text's vector depends on its batch (`tok.rs` says why), so the batches are the Python's.

use std::io::{BufRead, Write};

use tokenizers::Tokenizer;

use crate::Network;

// `semantic_index.py`'s `BATCH`, the texts the network takes at once.
pub const BATCH: usize = 8;

// The vectors of some texts, `rows * dim` floats, and `dim` (0 for no texts); or why there are none.
pub type Vectors = Result<(Vec<f32>, usize), String>;

// The vectors of `texts`, `batch` at a time.
//
// # Errors
// The tokenizer or the network refused a batch.
pub fn embed(t: &Tokenizer, net: &mut dyn Network, texts: &[String], batch: usize) -> Vectors {
    let mut out = Vec::new();
    let mut dim = 0;
    for chunk in texts.chunks(batch.max(1)) {
        let b = crate::tok::encode(t, chunk)?;
        let (rows, d) = net.cls(b.ids, b.mask, b.rows, b.len)?;
        dim = d;
        out.extend(crate::pool::normalized(&rows, d));
    }
    Ok((out, dim))
}

// The answer to the request `line`, its texts turned into vectors by `ask`.
pub fn answer(line: &str, ask: &mut dyn FnMut(&[String]) -> Vectors) -> Vec<u8> {
    let texts: Result<Vec<String>, String> =
        serde_json::from_str(line).map_err(|e| format!("a request is a JSON array of texts: {e}"));
    match texts.and_then(|texts| ask(&texts)) {
        Ok((vecs, dim)) => {
            let rows = vecs.len().checked_div(dim).unwrap_or(0);
            let mut said = format!("ok {rows} {dim}\n").into_bytes();
            said.extend(vecs.iter().flat_map(|x| x.to_le_bytes()));
            said
        }
        Err(e) => format!("err {}\n", e.replace('\n', " ")).into_bytes(),
    }
}

// `ready`, then the answer to each request line of `input` on `output` until the input ends.
//
// # Errors
// The output cannot be written.
pub fn serve(
    ask: &mut dyn FnMut(&[String]) -> Vectors,
    input: &mut dyn BufRead,
    output: &mut dyn Write,
) -> Result<(), String> {
    let mut said = b"ready\n".to_vec();
    let mut line = String::new();
    loop {
        output
            .write_all(&said)
            .and_then(|()| output.flush())
            .map_err(|e| format!("the answer could not be written: {e}"))?;
        line.clear();
        if input.read_line(&mut line).unwrap_or(0) == 0 {
            return Ok(());
        }
        said = answer(&line, ask);
    }
}

#[cfg(test)]
mod tests;
