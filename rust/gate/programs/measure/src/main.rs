// `karo-gate-measure`: `lib::dispatch` decides, and `karo_gate_program::main` prints its reply.

fn main() {
    karo_gate_program::main(
        karo_gate_program_measure::NAME,
        &karo_gate_program_measure::dispatch,
    );
}
