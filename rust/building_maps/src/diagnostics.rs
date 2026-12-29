// The reviewer's two picture measures, [`picture_diff`] (`make picture-diff`) and [`page_lit`] (`make page-lit`), and what both read
// with: their command lines ([`args`]) and their images ([`image`]).
//
// Research: the reviewer's measures - NONE: measurements for a reviewer, no map decision

use karo_gate_core::Reply;
use l7r_gate_research::Error;

pub mod args;
pub mod image;
pub mod page_lit;
pub mod picture_diff;

// A pixel count or index as a float: an image's pixels are far under 2^52, so the cast is exact.
#[expect(
    clippy::cast_precision_loss,
    reason = "pixel counts and indices, far under 2^52"
)]
fn f(n: usize) -> f64 {
    n as f64
}

fn reply(stdout: String, stderr: &str, code: i32) -> Reply {
    Reply {
        stdout,
        stderr: stderr.to_owned(),
        code,
    }
}

// A malformed command line: exit 2, nothing on stdout, and on stderr the usage and one line naming the tool and the complaint.
fn usage(usage: &str, tool: &str, complaint: &str) -> Reply {
    reply(
        String::new(),
        &format!("{usage}l7r-building-maps {tool}: error: {complaint}\n"),
        2,
    )
}

// A measure's report, or its refusal, exit 1: a `SystemExit` prints its message alone, any other error its class and message, the form
// of a Python traceback's last line.
fn answer(done: Result<String, Error>) -> Reply {
    match done {
        Ok(out) => reply(out, "", 0),
        Err(e) if e.kind == "SystemExit" => reply(String::new(), &format!("{}\n", e.message), 1),
        Err(e) => reply(String::new(), &crate::py::uncaught(&e), 1),
    }
}
