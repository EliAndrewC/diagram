// The embedder: it turns texts into the vectors of BGE-M3, the model by which the research search compares passages.
//
// WHY IT FOLLOWS `fastembed`: that Python library (0.9.1) made the stored index's vectors, and a new vector can be compared with them only
// where it is made the same way. So this crate takes the same model files, the same tokenizer settings, the same batches of eight, the same
// ONNX session on half the cores, and normalizes the first token's state as numpy does.
//
// It is a program of its own, which the gate's `semantic` crate runs through `scripts/gates/karo-gate.sh embed`, so that the gate never
// compiles ONNX Runtime.
//
// ONE MODEL FOR THE CONTAINER: `serve` holds none; it asks the one `l7r-embed host` every tree's searches share, starting it where none
// runs, and that server ends once no search has asked for `KARO_EMBED_IDLE_S` seconds.
//
// [`places`] holds one of the machine's places while the model is loaded, [`room`] waits for the memory it asks, [`paths`] finds the model and the runtime, [`tok`] loads the
// tokenizer, [`pool`] normalizes, [`serve`] speaks the protocol, [`host`] is the server and [`relay`] the way to it, [`model`] runs ONNX
// Runtime (the one part only the real model reaches: `tests/hooks/test-karo-gate.3.sh` drives it, the unit tests a stand-in [`Network`]).

pub mod host;
pub mod model;
pub mod paths;
pub mod places;
pub mod pool;
pub mod relay;
pub mod room;
pub mod serve;
pub mod tok;

use std::path::PathBuf;

// What a command prints and its exit status.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Reply {
    pub stdout: String,
    pub stderr: String,
    pub code: i32,
}

fn refuse(stderr: String, code: i32) -> Reply {
    Reply {
        stdout: String::new(),
        stderr,
        code,
    }
}

// The network: one batch's token ids and attention mask in, each row's first-token state out (`n * dim` floats) with `dim`.
pub trait Network {
    // # Errors
    // The runtime refused the batch.
    fn cls(
        &mut self,
        ids: Vec<i64>,
        mask: Vec<i64>,
        n: usize,
        len: usize,
    ) -> Result<(Vec<f32>, usize), String>;
}

// What opens the network for a command's options (ONNX Runtime in the binary, a stand-in in the tests).
pub type Opener = dyn Fn(&Options) -> Result<Box<dyn Network>, String>;

// What makes the command that starts a server for a command's options ([`relay::command`] in the binary, a stand-in in the tests).
pub type Starter = dyn Fn(&Options) -> std::process::Command;

// The commands' options: where the model is, the runtime, the threads, the batch and the seconds with no caller that end a server.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Options {
    pub model_dir: PathBuf,
    pub runtime: PathBuf,
    pub threads: usize,
    pub batch: usize,
    pub idle: u64,
}

const USAGE: &str =
    "usage: l7r-embed serve|host (--cache DIR | --model-dir DIR) [--threads N] [--batch N] [--runtime LIB] [--idle SECONDS]\n";

// The seconds with no caller after which a server ends, where `KARO_EMBED_IDLE_S` names none: a GUESS knob, long
// enough for a session's next search, short because the model's gigabyte is a tenth of the container's memory.
// PROCESS: MEMORY_BOUGHT_WITH_TIME.search_model_one
const IDLE: u64 = 120;

fn number<N: std::str::FromStr + PartialOrd + Default>(
    flag: &str,
    value: Option<&String>,
) -> Result<N, String> {
    value
        .and_then(|v| v.parse().ok())
        .filter(|n| *n > N::default())
        .ok_or_else(|| format!("l7r-embed: {flag} wants a positive number\n{USAGE}"))
}

// A command's options from its arguments and the environment.
//
// # Errors
// An unknown option, a bad number, or no model named.
pub fn options(args: &[String], var: &dyn Fn(&str) -> String) -> Result<Options, String> {
    let mut cache = None;
    let mut model_dir = None;
    let mut threads = None;
    let mut batch = serve::BATCH;
    let mut idle = var("KARO_EMBED_IDLE_S").parse().unwrap_or(IDLE);
    let mut runtime = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--cache" => cache = it.next().map(PathBuf::from),
            "--model-dir" => model_dir = it.next().map(PathBuf::from),
            "--threads" => threads = Some(number(a, it.next())?),
            "--batch" => batch = number(a, it.next())?,
            "--idle" => idle = number(a, it.next())?,
            "--runtime" => runtime = it.next().map(PathBuf::from),
            other => return Err(format!("l7r-embed: unknown option {other:?}\n{USAGE}")),
        }
    }
    let model_dir = match (model_dir, cache) {
        (Some(d), _) => d,
        (None, Some(c)) => {
            paths::snapshot(&c, paths::REPO).map_err(|e| format!("l7r-embed: {e}\n"))?
        }
        (None, None) => return Err(USAGE.to_owned()),
    };
    // whole paths, a link followed: the server stands in no tree, and two names of one model are one server
    let runtime = runtime.unwrap_or_else(|| paths::runtime(var));
    Ok(Options {
        model_dir: model_dir.canonicalize().unwrap_or(model_dir),
        runtime: std::path::absolute(&runtime).unwrap_or(runtime),
        threads: threads.unwrap_or_else(|| paths::threads(&paths::online_cpus())),
        batch,
        idle,
    })
}

// The command line: `serve` reading requests from `input` and answering on `output` (the process's stdin and stdout) through the server
// `start` starts at need; `host` being that server, the network opened by `open` (ONNX Runtime in the binary, a stand-in in the tests);
// `say` prints a line as it happens, a wait's.
#[must_use]
pub fn cli(
    args: &[String],
    var: &dyn Fn(&str) -> String,
    open: &Opener,
    start: &Starter,
    say: fn(&str),
    input: &mut dyn std::io::BufRead,
    output: &mut dyn std::io::Write,
) -> Reply {
    let command = args.first().map_or("", String::as_str);
    if !["serve", "host"].contains(&command) {
        return refuse(USAGE.to_owned(), 2);
    }
    let o = match options(&args[1..], var) {
        Ok(o) => o,
        // a usage error exits 2; a model that is not in the cache is a refusal, 1
        Err(e) => {
            return refuse(
                e.clone(),
                if e.starts_with("l7r-embed: the model") {
                    1
                } else {
                    2
                },
            )
        }
    };
    let done = if command == "host" {
        host::host(&o, var, &say, &|| Ok((tok::load(&o.model_dir)?, open(&o)?)))
    } else {
        let start = || start(&o);
        let mut relay = relay::Relay::new(&o, &start, say);
        // `ready` is said once the model answers, so a server that cannot start is a refusal and never a lost request
        relay
            .ask(&[])
            .and_then(|_| serve::serve(&mut |texts| relay.ask(texts), input, output))
    };
    match done {
        Ok(()) => Reply::default(),
        Err(e) => refuse(format!("l7r-embed: {e}\n"), 1),
    }
}

// The environment, as [`options`] reads it.
#[must_use]
pub fn env_var(name: &str) -> String {
    std::env::var(name).unwrap_or_default()
}

#[cfg(test)]
pub(crate) mod testkit;

#[cfg(test)]
mod tests;
