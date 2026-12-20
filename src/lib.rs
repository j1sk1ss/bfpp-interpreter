mod compiler;

use compiler::Command;
use std::io::{Read, Write};

struct Frame {
    cells: Vec<u8>,
    pos: usize,
    args: [u8; 10],
    last_return: u8,
    return_pc: usize,
}

impl Frame {
    fn new(size: usize, return_pc: usize) -> Self {
        Self {
            cells: vec![0; size],
            pos: 0,
            args: [0; 10],
            last_return: 0,
            return_pc,
        }
    }
}

pub fn run(
    source: &[u8],
    dialect: &str,
    tape: &str,
    mut input: impl Read,
    mut output: impl Write,
) -> Result<(), String> {
    let bfpp = match dialect {
        "bf" => false,
        "bfpp" => true,
        _ => return Err(format!("unknown dialect: {dialect}")),
    };
    let code = compiler::compile(source, bfpp)?;
    let (size, limit) = match tape {
        "fixed" => (30000, 30000),
        "grow" => (1024, 1024 * 1024),
        _ => return Err(format!("unknown tape: {tape}")),
    };

    let mut stack: Vec<Frame> = Vec::new();
    let mut frame = Frame::new(size, 0);
    let mut pc = 0;
    while pc < code.len() {
        let mut next = pc + 1;
        let pos = frame.pos;
        let cell = frame.cells[pos];
        match code[pc] {
            Command::Add(amount) => frame.cells[pos] = cell.wrapping_add(amount),
            Command::Move(amount) => {
                let target = pos as isize + amount;
                if target < 0 || target as usize >= limit {
                    return Err(format!(
                        "runtime error [bf_err_tape_bounds] at pc={pc}: tape move out of bounds at pc={pc}"
                    ));
                }
                frame.pos = target as usize;
                if frame.pos >= frame.cells.len() {
                    frame.cells.resize((frame.pos + 1).next_power_of_two(), 0);
                }
            }
            Command::Input => {
                let mut byte = [0];
                frame.cells[pos] = if input.read_exact(&mut byte).is_ok() {
                    byte[0]
                } else {
                    0
                };
            }
            Command::Output => {
                output.write_all(&[cell]).map_err(|_| {
                    format!("runtime error [bf_err_io] at pc={pc}: output error at pc={pc}")
                })?;
            }
            Command::LoopStart(end) => {
                if cell == 0 {
                    next = end;
                }
            }
            Command::LoopEnd(start) => {
                if cell != 0 {
                    next = start;
                }
            }
            Command::Clear => frame.cells[pos] = 0,
            Command::Jump(target) => next = target,
            Command::Call(target) => {
                if stack.len() >= 127 {
                    return Err(format!(
                        "runtime error [bf_err_call_depth] at pc={pc}: maximum call depth (128) exceeded"
                    ));
                }
                stack.push(frame);
                frame = Frame::new(size, next);
                next = target;
            }
            Command::Return => {
                let Some(caller) = stack.pop() else {
                    break;
                };
                next = frame.return_pc;
                frame = caller;
                frame.last_return = cell;
            }
            Command::LoadReturn => frame.cells[pos] = frame.last_return,
            Command::LoadArg(index) => {
                if let Some(caller) = stack.last() {
                    frame.cells[pos] = caller.args[index];
                }
            }
            Command::StoreArg(index) => frame.args[index] = cell,
        }
        pc = next;
    }
    output
        .flush()
        .map_err(|_| format!("runtime error [bf_err_io] at pc={pc}: flush failed"))
}
