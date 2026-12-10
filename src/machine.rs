use crate::compiler::Instruction;
use std::io::{Read, Write};

#[derive(Clone, Copy)]
pub enum TapeKind {
    Fixed,
    Grow,
}

struct Frame {
    tape: Vec<u8>,
    position: usize,
    args: [u8; 10],
    last_return: u8,
    return_pc: usize,
}

impl Frame {
    fn new(kind: TapeKind, return_pc: usize) -> Self {
        let size = match kind {
            TapeKind::Fixed => 30_000,
            TapeKind::Grow => 1024,
        };
        Self {
            tape: vec![0; size],
            position: 0,
            args: [0; 10],
            last_return: 0,
            return_pc,
        }
    }

    fn move_by(&mut self, delta: isize, kind: TapeKind) -> bool {
        let Some(next) = self.position.checked_add_signed(delta) else {
            return false;
        };
        if next >= self.tape.len() {
            if matches!(kind, TapeKind::Fixed) || next >= 1024 * 1024 {
                return false;
            }
            self.tape.resize((next + 1).next_power_of_two(), 0);
        }
        self.position = next;
        true
    }
}

pub fn run(
    code: &[Instruction],
    kind: TapeKind,
    mut input: impl Read,
    mut output: impl Write,
) -> Result<(), String> {
    use Instruction::*;
    let mut frame = Frame::new(kind, 0);
    let mut callers: Vec<Frame> = Vec::new();
    let mut pc = 0;
    while pc < code.len() {
        let here = pc;
        pc += 1;
        let pos = frame.position;
        match code[here] {
            Add(delta) => frame.tape[pos] = frame.tape[pos].wrapping_add(delta),
            Move(delta) => {
                if !frame.move_by(delta, kind) {
                    return Err(format!(
                        "runtime error [bf_err_tape_bounds] at pc={here}: tape move out of bounds"
                    ));
                }
            }
            Input => {
                let mut byte = [0];
                match input.read_exact(&mut byte) {
                    Ok(()) => frame.tape[pos] = byte[0],
                    Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => frame.tape[pos] = 0,
                    Err(e) => return Err(format!("runtime error [bf_err_io] at pc={here}: {e}")),
                }
            }
            Output => output
                .write_all(&[frame.tape[pos]])
                .map_err(|e| format!("runtime error [bf_err_io] at pc={here}: {e}"))?,
            Clear => frame.tape[pos] = 0,
            IfZero(target) => {
                if frame.tape[pos] == 0 {
                    pc = target;
                }
            }
            IfNonzero(target) => {
                if frame.tape[pos] != 0 {
                    pc = target;
                }
            }
            Jump(target) => pc = target,
            Call(target) => {
                if callers.len() + 1 >= 128 {
                    return Err(format!("runtime error [bf_err_call_depth] at pc={here}: maximum call depth (128) exceeded"));
                }
                callers.push(frame);
                frame = Frame::new(kind, pc);
                pc = target;
            }
            Return => {
                let Some(mut caller) = callers.pop() else {
                    break;
                };
                caller.last_return = frame.tape[pos];
                pc = frame.return_pc;
                frame = caller;
            }
            StoreArg(index) => frame.args[index] = frame.tape[pos],
            LoadArg(index) => {
                if let Some(caller) = callers.last() {
                    frame.tape[pos] = caller.args[index];
                }
            }
            LoadReturn => frame.tape[pos] = frame.last_return,
        }
    }
    output
        .flush()
        .map_err(|e| format!("runtime error [bf_err_io] at pc={pc}: {e}"))
}
