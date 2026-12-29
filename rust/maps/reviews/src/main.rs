// `karo-maps-reviews`: the map project's reviews, a program that `.settings/project/reviews.toml` lists - `lib::dispatch` decides;
// `karo_gate_program::main` prints its reply.

fn main() {
    karo_gate_program::main(karo_maps_reviews::NAME, &karo_maps_reviews::dispatch);
}
