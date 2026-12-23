// `l7r-gate-task`: the gate's task verbs - `lib::dispatch` decides; `l7r_gate_program::main` prints its reply.

fn main() {
    l7r_gate_program::main(
        l7r_gate_program_task::NAME,
        &l7r_gate_program_task::dispatch,
    );
}
