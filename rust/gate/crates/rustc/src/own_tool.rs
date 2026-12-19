// WHOSE BUILD REFUSED (489 T66): in a builder's tree that edited a crate `l7r-rust` only builds on, `scripts/gates/l7r-gate.sh` runs
// develop's kept build of it and says so in one line, its commit and the setting that runs the tree's own. The line stands above all a
// run prints, so a red repeats it last, where its reader looks.

use crate::Reply;

// The variable the launcher hands its line in.
pub const KEPT: &str = "L7R_GATE_KEPT";

// The run's reply, a refusal's closed by the launcher's line; a green's, and one with no line handed, as it was.
#[must_use]
pub fn repeated(mut reply: Reply, kept: &str) -> Reply {
    if reply.code != 0 && !kept.is_empty() {
        reply.stderr.push_str(kept);
        reply.stderr.push('\n');
    }
    reply
}

#[cfg(test)]
mod tests {
    use super::{repeated, Reply};

    fn after(code: i32, kept: &str) -> String {
        let reply = Reply {
            stdout: String::new(),
            stderr: "why\n".to_owned(),
            code,
        };
        repeated(reply, kept).stderr
    }

    #[test]
    fn a_refusal_alone_repeats_the_launcher_s_line() {
        assert_eq!(after(1, "kept build"), "why\nkept build\n");
        assert_eq!(after(0, "kept build"), "why\n");
        assert_eq!(after(1, ""), "why\n");
    }
}
