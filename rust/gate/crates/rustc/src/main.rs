// `karo-rust`: the `rust` verb of `karo-gate` alone. `scripts/gates/karo-gate.sh rust <cmd> ...` runs it with the words after `rust`.

use karo_gate_core::own_tool;

fn main() {
    karo_gate_core::program::started();
    let args: Vec<String> = std::env::args().skip(1).collect();
    // the command as the launcher was given it, `rust` first, for the refusal outside this project's make
    let asked = [&["rust".to_owned()], &args[..]].concat();
    let reply = own_tool::run(|| {
        karo_gate_core::via_make::refused_here(&asked, || {
            std::env::current_dir().unwrap_or_default()
        })
        .unwrap_or_else(|| karo_gate_rustc::rustc::cli(&args))
    });
    print!("{}", reply.stdout);
    eprint!("{}", reply.stderr);
    std::process::exit(reply.code);
}
