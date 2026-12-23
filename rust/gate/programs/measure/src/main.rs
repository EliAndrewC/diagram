// `l7r-gate-measure`: `lib::dispatch` decides, and `l7r_gate_program::main` prints its reply.

fn main() {
    l7r_gate_program::main(
        l7r_gate_program_measure::NAME,
        &l7r_gate_program_measure::dispatch,
    );
}
