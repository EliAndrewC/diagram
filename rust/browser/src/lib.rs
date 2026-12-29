// The one crate that drives a browser: headless Chromium over the `DevTools` protocol. It serves the source archive's fetches and renders
// (`serve`, run by the gate's `archive` crate), the glyph crop of a depiction bundle (`crop`) and the two screenshots of a page that the
// building maps' engine compares (`lit`). It is a binary of its own, reached as a program (`scripts/gates/karo-gate.sh browser ...`), so
// that neither the gate nor the guard ever compiles it.
//
// Throughout, a page is opened, set up and driven with the commands Playwright 1.62 sends, so that it lays out, draws and fails as it
// does under that well-known driver; where a function stands for a Playwright call, its comment names the call.
//
// [`cdp`] is the pipe, [`chromium`] which binary and its switches, [`page`] a context's pages, [`get`] the context's plain request,
// [`url`] a URL as that request reads it, and [`serve`], [`crop`] and [`lit`] the commands.

pub mod base64;
pub mod cdp;
pub mod chromium;
pub mod crop;
pub mod get;
pub mod lit;
pub mod page;
pub mod serve;
pub mod url;

#[cfg(test)]
pub(crate) mod testkit;

use std::path::Path;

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

const USAGE: &str = "usage: l7r-browser serve [--user-agent UA] [--ignore-https-errors] [--size WxH] | crop <page> <key> <out> | lit <page> <key> <before.png> <after.png> [--vector]\n";

// `serve`'s options: the context's user agent, whether it ignores certificate errors, and its viewport (1280 x 720, Playwright's
// default).
fn serve_options(args: &[String]) -> Result<page::Options, String> {
    let mut options = page::Options {
        width: 1280,
        height: 720,
        user_agent: None,
        ignore_https_errors: false,
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--user-agent" => options.user_agent = it.next().cloned(),
            "--ignore-https-errors" => options.ignore_https_errors = true,
            "--size" => {
                let size = it.next().cloned().unwrap_or_default();
                let (w, h) = size.split_once('x').unwrap_or_default();
                options.width = w
                    .parse()
                    .map_err(|_| format!("l7r-browser: bad --size {size:?}\n"))?;
                options.height = h
                    .parse()
                    .map_err(|_| format!("l7r-browser: bad --size {size:?}\n"))?;
            }
            other => return Err(format!("l7r-browser: unknown option {other:?}\n{USAGE}")),
        }
    }
    Ok(options)
}

// The command line, `serve` reading `input` and answering on `output` (the process's stdin and stdout).
#[must_use]
pub fn cli(
    args: &[String],
    var: &dyn Fn(&str) -> String,
    input: &mut dyn std::io::BufRead,
    output: &mut dyn std::io::Write,
) -> Reply {
    match args.first().map(String::as_str) {
        Some("serve") => {
            let options = match serve_options(&args[1..]) {
                Ok(o) => o,
                Err(e) => return refuse(e, 2),
            };
            let mut b = match page::Browser::open(var, options) {
                Ok(b) => b,
                Err(e) => return refuse(format!("l7r-browser: {e}\n"), 1),
            };
            let ua = match b.options.user_agent.clone() {
                Some(ua) => ua,
                None => b
                    .launched
                    .cdp
                    .call("Browser.getVersion", serde_json::json!({}), None)
                    .ok()
                    .and_then(|v| v.get("userAgent")?.as_str().map(str::to_owned))
                    .unwrap_or_default(),
            };
            serve::serve(&mut b, &ua, input, output);
            Reply::default()
        }
        Some("crop") if args.len() == 4 => {
            let crop = page::Browser::open(var, crop::options()).and_then(|mut b| {
                crop::crop(&mut b, Path::new(&args[1]), &args[2], Path::new(&args[3]))
            });
            match crop {
                Ok(()) => Reply::default(),
                Err(e) => refuse(format!("l7r-browser crop: {e}\n"), 1),
            }
        }
        Some("lit") if (5..=6).contains(&args.len()) => {
            let vector = match args.get(5).map(String::as_str) {
                None => false,
                Some("--vector") => true,
                Some(_) => return refuse(USAGE.to_owned(), 2),
            };
            lit_command(&args[1..5], var, vector)
        }
        _ => refuse(USAGE.to_owned(), 2),
    }
}

// `lit <page> <key> <before.png> <after.png> [--vector]`: the two screenshots written, and the page's mode, zoom, screen transform and
// viewBox printed as one JSON line.
fn lit_command(args: &[String], var: &dyn Fn(&str) -> String, vector: bool) -> Reply {
    let done = page::Browser::open(var, lit::options())
        .and_then(|mut b| lit::lit(&mut b, Path::new(&args[0]), &args[1], vector))
        .and_then(|got| {
            for (at, png) in [(&args[2], &got.before), (&args[3], &got.after)] {
                std::fs::write(at, png).map_err(|e| format!("{at}: {e}"))?;
            }
            Ok(serde_json::json!({"mode": got.mode, "zoom": got.zoom, "ctm": got.ctm, "viewbox": got.viewbox}))
        });
    match done {
        Ok(v) => Reply {
            stdout: format!("{v}\n"),
            ..Reply::default()
        },
        Err(e) => refuse(format!("l7r-browser lit: {e}\n"), 1),
    }
}

#[cfg(test)]
mod tests;
