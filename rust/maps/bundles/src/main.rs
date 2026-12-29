// `karo-maps-bundles`: what the maps and their research add to the round arbiter's work, a program that `.settings/project/bundles.toml`
// lists - `lib::dispatch` decides; `karo_gate_program::main` prints its reply.

fn main() {
    karo_gate_program::main(karo_maps_bundles::NAME, &karo_maps_bundles::dispatch);
}
