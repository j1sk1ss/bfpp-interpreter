use std::collections::BTreeMap;

use crate::program::{Instruction, Program};

#[derive(PartialEq, Eq)]
pub(crate) enum Dialect {
    Bf,
    Bfpp,
}

fn syntax_error(offset: usize, reason: &str) -> String {
    format!("compile error [bf_err_syntax] at {offset}: {reason}")
}

pub(crate) fn compile(source: &[u8], dialect: Dialect) -> Result<Program, String> {
    let mut instructions = Vec::new();
    let mut labels = BTreeMap::new();
    let mut loops = Vec::new();
    let mut in_comment = false;
    let mut cursor = 0;

    while cursor < source.len() {
        let command = source[cursor];
        let offset = cursor;
        cursor += 1;

        if dialect == Dialect::Bfpp && command == b'/' {
            in_comment = !in_comment;
            continue;
        }
        if in_comment {
            continue;
        }

        let instruction = match command {
            b'+' | b'-' | b'>' | b'<' => {
                cursor = compile_run(source, offset, &mut instructions);
                continue;
            }
            b',' => Instruction::Input,
            b'.' => Instruction::Output,
            b'[' => {
                loops.push(instructions.len());
                Instruction::JumpIfZero(0)
            }
            b']' => {
                let Some(opening) = loops.pop() else {
                    return Err(syntax_error(
                        offset,
                        &format!("unmatched closing bracket at byte {offset}"),
                    ));
                };
                instructions[opening] = Instruction::JumpIfZero(instructions.len() + 1);
                Instruction::JumpIfNonzero(opening + 1)
            }
            _ if dialect == Dialect::Bf => continue,
            b'*' => Instruction::Reset,
            b'^' | b'&' => {
                if cursor == source.len() || !source[cursor].is_ascii_lowercase() {
                    let reason =
                        format!("'{}' must be followed by a label a-z", char::from(command));
                    return Err(syntax_error(offset, &reason));
                }
                let label = source[cursor];
                cursor += 1;
                if command == b'^' {
                    Instruction::Jump(label)
                } else {
                    Instruction::Call(label)
                }
            }
            b'#' => {
                if cursor == source.len() || !source[cursor].is_ascii_digit() {
                    return Err(syntax_error(
                        offset,
                        "'#' must be followed by an argument index 0-9",
                    ));
                }
                let digit = source[cursor];
                cursor += 1;
                Instruction::LoadArgument(usize::from(digit - b'0'))
            }
            b'!' => Instruction::Return,
            b'$' => Instruction::LoadReturn,
            b'0'..=b'9' => Instruction::StoreArgument(usize::from(command - b'0')),
            b'a'..=b'z' => {
                labels.entry(command).or_insert(instructions.len());
                continue;
            }
            _ => continue,
        };
        instructions.push(instruction);
    }

    if in_comment {
        return Err(syntax_error(source.len(), "unterminated '/' comment"));
    }
    if !loops.is_empty() {
        return Err(syntax_error(source.len(), "unmatched opening bracket"));
    }

    for &instruction in &instructions {
        let label = match instruction {
            Instruction::Jump(label) | Instruction::Call(label) => label,
            _ => continue,
        };
        if !labels.contains_key(&label) {
            return Err(syntax_error(
                0,
                &format!("undefined label '{}'", char::from(label)),
            ));
        }
    }

    Ok(Program {
        instructions,
        labels,
    })
}

fn compile_run(source: &[u8], start: usize, instructions: &mut Vec<Instruction>) -> usize {
    let is_move = matches!(source[start], b'>' | b'<');
    let (positive, negative) = if is_move { (b'>', b'<') } else { (b'+', b'-') };
    let mut cursor = start;
    let mut amount: isize = 0;

    while cursor < source.len() {
        let command = source[cursor];
        if command == positive {
            amount += 1;
        } else if command == negative {
            amount -= 1;
        } else {
            break;
        }
        cursor += 1;
    }

    while amount != 0 {
        let chunk = amount.clamp(i32::MIN as isize, i32::MAX as isize) as i32;
        if is_move {
            instructions.push(Instruction::Move(chunk));
        } else {
            instructions.push(Instruction::Add(chunk));
        }
        amount -= chunk as isize;
    }

    cursor
}
