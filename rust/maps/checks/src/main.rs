// `karo-maps-checks`: the map project's checks, a program that `.settings/project/checks.toml` lists - `lib::dispatch` decides;
// `karo_gate_program::main` prints its reply.

fn main() {
    karo_gate_program::main(karo_maps_checks::NAME, &karo_maps_checks::dispatch);
}
