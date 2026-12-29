// `l7r-pool`: this crate's own program, for the work-budget review's counting run (`counts <tree>`, a counting build alone) and the other
// pool commands. It works on the tree `KARO_GATE_TREE` names where that is set, else on the working directory.
//
// Research: plumbing - NONE: prints the command's reply

fn main() {
    karo_text::env::started();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let tree = std::env::var("KARO_GATE_TREE").unwrap_or_else(|_| ".".to_owned());
    let (out, err, code) = l7r_gate_pool::cli(&args, std::path::Path::new(&tree));
    // written, not `print!`ed: a reader gone (a closed pipe) is no panic
    let _ = std::io::Write::write_all(&mut std::io::stdout(), out.as_bytes());
    let _ = std::io::Write::write_all(&mut std::io::stderr(), err.as_bytes());
    std::process::exit(code);
}
