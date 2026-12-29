// `karo-maps-landing`: what a landing asks of the map project, a program that `.settings/project/landing.toml` lists - `lib::dispatch`
// decides; `karo_gate_program::main` prints its reply.

fn main() {
    karo_gate_program::main(karo_maps_landing::NAME, &karo_maps_landing::dispatch);
}
