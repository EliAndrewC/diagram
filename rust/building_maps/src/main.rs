// `l7r-building-maps`: the building-map engine's command, which `scripts/gates/karo-gate.sh building-maps ...` runs.
//
// Research:
//     the binary - NONE: prints the command's reply

fn main() {
    karo_gate_core::program::started();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let tree = std::env::var("KARO_GATE_TREE").unwrap_or_else(|_| ".".to_owned());
    let reply = l7r_building_maps::cli_in(
        &args,
        std::path::Path::new(&tree),
        &mut std::io::stdin().lock(),
    );
    // written, not `print!`ed, which panics where the reader is gone (a closed pipe); with no reader there is nobody to tell
    let _ = std::io::Write::write_all(&mut std::io::stdout(), reply.stdout.as_bytes());
    let _ = std::io::Write::write_all(&mut std::io::stderr(), reply.stderr.as_bytes());
    std::process::exit(reply.code);
}
