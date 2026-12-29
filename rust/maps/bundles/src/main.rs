// `l7r-maps-bundles`: what the maps and their research add to the round arbiter's work, a program that `.settings/project/bundles.toml`
// lists - `lib::dispatch` decides; `l7r_gate_program::main` prints its reply.

fn main() {
    l7r_gate_program::main(l7r_maps_bundles::NAME, &l7r_maps_bundles::dispatch);
}
