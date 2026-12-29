// `l7r-maps-checks`: the map project's checks, a program that `.settings/project/checks.toml` lists - `lib::dispatch` decides;
// `l7r_gate_program::main` prints its reply.

fn main() {
    l7r_gate_program::main(l7r_maps_checks::NAME, &l7r_maps_checks::dispatch);
}
