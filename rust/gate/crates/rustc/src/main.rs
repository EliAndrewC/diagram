// `l7r-rust`: the `rust` verb of `l7r-gate` alone. `scripts/gates/l7r-gate.sh rust <cmd> ...` runs it with the words after `rust`.

use l7r_gate_core::own_tool;

fn main() {
    l7r_gate_core::program::started();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let reply = own_tool::run(|| l7r_gate_rustc::rustc::cli(&args));
    print!("{}", reply.stdout);
    eprint!("{}", reply.stderr);
    std::process::exit(reply.code);
}
