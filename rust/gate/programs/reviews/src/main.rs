// `karo-gate-reviews`: the gate's program for the reviews - `lib::dispatch` decides; `karo_gate_program::main` prints its reply.

fn main() {
    karo_gate_program::main(
        karo_gate_program_reviews::NAME,
        &karo_gate_program_reviews::dispatch,
    );
}
