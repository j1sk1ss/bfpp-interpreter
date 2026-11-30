use std::io::{self, Read, Write};

use crate::{
    program::{Instruction, Program},
    tape::{Tape, TapeKind},
};

const MAX_CALL_DEPTH: usize = 128;

struct Frame {
    tape: Tape,
    arguments: [u8; 10],
    last_return: u8,
}

impl Frame {
    fn new(tape_kind: TapeKind) -> Self {
        Self {
            tape: Tape::new(tape_kind),
            arguments: [0; 10],
            last_return: 0,
        }
    }
}

pub(crate) fn execute(program: &Program, tape_kind: TapeKind) -> Result<(), String> {
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    let mut frame = Frame::new(tape_kind);
    let mut callers = Vec::new();
    let mut pc = 0;

    while pc < program.instructions.len() {
        let mut next_pc = pc + 1;

        match program.instructions[pc] {
            Instruction::Add(amount) => {
                let value = frame.tape.read().wrapping_add(amount as u8);
                frame.tape.write(value);
            }
            Instruction::Move(amount) => {
                if !frame.tape.try_move(amount) {
                    return Err(format!(
                        "runtime error [bf_err_tape_bounds] at pc={pc}: tape move out of bounds at pc={pc}"
                    ));
                }
            }
            Instruction::Input => {
                let mut byte = [0];
                if input.read_exact(&mut byte).is_err() {
                    byte[0] = 0;
                }
                frame.tape.write(byte[0]);
            }
            Instruction::Output => {
                if output.write_all(&[frame.tape.read()]).is_err() {
                    return Err(format!(
                        "runtime error [bf_err_io] at pc={pc}: output error at pc={pc}"
                    ));
                }
            }
            Instruction::JumpIfZero(target) => {
                if frame.tape.read() == 0 {
                    next_pc = target;
                }
            }
            Instruction::JumpIfNonzero(target) => {
                if frame.tape.read() != 0 {
                    next_pc = target;
                }
            }
            Instruction::Reset => frame.tape.write(0),
            Instruction::Jump(label) => next_pc = program.labels[&label],
            Instruction::Call(label) => {
                if callers.len() + 1 >= MAX_CALL_DEPTH {
                    return Err(format!(
                        "runtime error [bf_err_call_depth] at pc={pc}: maximum call depth ({MAX_CALL_DEPTH}) exceeded"
                    ));
                }
                callers.push((frame, next_pc));
                frame = Frame::new(tape_kind);
                next_pc = program.labels[&label];
            }
            Instruction::Return => {
                let Some((mut caller, return_pc)) = callers.pop() else {
                    break;
                };
                caller.last_return = frame.tape.read();
                frame = caller;
                next_pc = return_pc;
            }
            Instruction::LoadArgument(index) => {
                if let Some((caller, _)) = callers.last() {
                    frame.tape.write(caller.arguments[index]);
                }
            }
            Instruction::StoreArgument(index) => frame.arguments[index] = frame.tape.read(),
            Instruction::LoadReturn => frame.tape.write(frame.last_return),
        }
        pc = next_pc;
    }

    if output.flush().is_err() {
        let end = program.instructions.len();
        return Err(format!(
            "runtime error [bf_err_io] at pc={end}: flush failed"
        ));
    }
    Ok(())
}
