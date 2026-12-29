// `karo-maps-lane`: what the map project runs beside the lane's builders, a program that `.settings/project/lane.toml` lists -
// `lib::dispatch` decides; `karo_gate_program::main` prints its reply.

fn main() {
    karo_gate_program::main(karo_maps_lane::NAME, &karo_maps_lane::dispatch);
}
