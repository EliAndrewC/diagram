// `karo-maps-guards`: the map project's guards, asked by a hook's call through the program that `.settings/project/guards.toml` lists -
// `lib::answer` decides; this prints its reply and exits with its code. It judges within `karo-guard`'s own memory bound, and in the
// directory the hook was called in.

use std::io::Write;

use karo_os::bounded::{most, Bounded, OVER};

#[global_allocator]
static MEMORY: Bounded = Bounded::new(over);

fn main() {
    karo_text::env::started();
    MEMORY.hold_to(most(std::env::var("KARO_GUARD_MOST_MB").ok().as_deref()));
    let args: Vec<String> = std::env::args().skip(1).collect();
    let stand = |at: &str| {
        // one that is gone leaves the project's top, where the program was started
        let _ = std::env::set_current_dir(at);
    };
    let reply = karo_maps_guards::answer(&args, &mut std::io::stdin(), &stand);
    print!("{}", reply.stdout);
    eprint!("{}", reply.stderr);
    std::process::exit(reply.code);
}

// The end of a call that would hold more memory than its bound: no answer, which `listed-hooks` says and logs.
fn over() {
    let _ = std::io::stderr().write_all(b"karo-maps-guards: past its memory bound\n");
    std::process::exit(OVER);
}
