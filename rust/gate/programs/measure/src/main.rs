// `l7r-gate-measure`: the gate's program for the measurements (499 T38) - `lib::dispatch` decides; `l7r_gate_program::main` prints its reply.

fn main() {
    l7r_gate_program::main(
        l7r_gate_program_measure::NAME,
        &l7r_gate_program_measure::dispatch,
    );
}
