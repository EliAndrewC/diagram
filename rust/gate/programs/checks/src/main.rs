// `l7r-gate-checks`: the gate's program for the checks (499 T38) - `lib::dispatch` decides; `l7r_gate_program::main` prints its reply.

fn main() {
    l7r_gate_program::main(
        l7r_gate_program_checks::NAME,
        &l7r_gate_program_checks::dispatch,
    );
}
