use std::io::{Read, Write};

use crate::tape::{Tape, TapeKind};
use crate::{Instruction, Program};

#[derive(Debug)]
pub enum RuntimeErrorKind {
    TapeBounds,
    CallDepth,
    Io,
    Internal,
}

#[derive(Debug)]
pub struct RuntimeError {
    pub kind: RuntimeErrorKind,
    pub pc: usize, // program counter, индекс инструкции в program.instructions
    pub message: String,
}

// отдельная лента для основной программы / вызова функции
struct Frame {
    tape: Tape,
    return_pc: usize, // запоминаем, с какой pc мы запустили данный фрейм. То есть с какого места продолжать, когда выйдем из фрейма
    arguments: [u8; 10],
    last_return: u8, // поддерживаем значение последнего вызова функции
}

impl Frame {
    fn new(tape_kind: TapeKind, return_pc: usize) -> Self {
        Self {
            tape: Tape::new(tape_kind),
            return_pc,
            arguments: [0; 10],
            last_return: 0,
        }
    }
}

pub fn run(
    program: &Program,
    tape_kind: TapeKind,
    input: &mut impl Read,
    output: &mut impl Write,
) -> Result<(), RuntimeError> {
    // создаем один фрейм - это и есть main нашей программs
    let mut frames = vec![Frame::new(tape_kind, 0)];
    let mut pc = 0;

    while let Some(instruction) = program.instructions.get(pc) {
        // достаем последний (активный) фрейм, на котором будем исполнять текущую инструкцию
        let frame_index = frames.len() - 1;
        let error = |kind, message: String| RuntimeError { pc, kind, message }; // замыкание для удобного создрания ошибок типа RuntimeError

        // разыменовываем ссылку
        match *instruction {
            Instruction::Add(amount) => frames[frame_index].tape.add(amount),
            Instruction::Move(amount) => {
                frames[frame_index].tape.move_by(amount).map_err(|_| {
                    error(
                        RuntimeErrorKind::TapeBounds,
                        format!("tape move out of bounds at pc={pc}"),
                    )
                })?
            } // error() создает RuntimeError, map_err парсит TapeBoundsError в RuntimeError
            Instruction::Input => {
                // считываем один байт в массив
                let mut byte = [0];
                // unwrap_or парсит enum Result<usize, io::Error> и достает count из Ok(count) или возвращает 0
                if input.read(&mut byte).unwrap_or(0) == 0 {
                    byte[0] = 0;
                }
                // и записываем в текущую ячейку
                frames[frame_index].tape.set(byte[0]);
            }
            Instruction::Output => output
                .write_all(&[frames[frame_index].tape.get()])
                .map_err(|_| error(RuntimeErrorKind::Io, format!("output error at pc={pc}")))?,
            Instruction::JumpIfZero(target) if frames[frame_index].tape.get() == 0 => {
                pc = target;
                continue;
            }
            Instruction::JumpIfNonzero(target) if frames[frame_index].tape.get() != 0 => {
                pc = target;
                continue;
            }
            Instruction::JumpIfZero(_) | Instruction::JumpIfNonzero(_) => {}
            Instruction::Zero => frames[frame_index].tape.set(0),
            Instruction::Jump(target) => {
                pc = target;
                continue;
            }
            Instruction::Call(target) => {
                if frames.len() >= 128 {
                    return Err(error(
                        RuntimeErrorKind::CallDepth,
                        "maximum call depth (128) exceeded".into(),
                    )); // Err() это как раз одно из значений enum Result
                }
                // создаем новый фрейм для выполнения фунции
                frames.push(Frame::new(tape_kind, pc + 1));
                pc = target; // переводим счетчик на место, с которого должна выполняться функция
                continue;
            }
            Instruction::ReturnOrHalt => {
                if frame_index == 0 {
                    break;
                }
                let value = frames[frame_index].tape.get();
                pc = frames[frame_index].return_pc; // возвращаем каретку на место вызовы функции
                frames.pop(); // удаляем фрейм вызова функции
                frames[frame_index - 1].last_return = value; // запоминаем результат работы функции в фрейм-родитель
                continue;
            }
            Instruction::LoadArg(argument) => {
                if frame_index > 0 {
                    let value = *frames[frame_index - 1] // берем фрейм-родитель и достаем значение аргументы
                        .arguments
                        .get(usize::from(argument)) // возвращает Option<&u8>
                        .ok_or_else(|| {
                            error(RuntimeErrorKind::Internal, "invalid argument index".into())
                        })?; // ok_or_else превращает Option в Result
                    frames[frame_index].tape.set(value); // передаем это значение в текущий фрейм
                }
            }
            Instruction::StoreArg(argument) => {
                let value = frames[frame_index].tape.get(); // достаем текущее значение ячейки
                *frames[frame_index] // ставим ее в аргумент текущего фрейма
                    .arguments
                    .get_mut(usize::from(argument)) // возвращаем мутабельную ссылку Some(&mut u8)
                    .ok_or_else(|| {
                        error(RuntimeErrorKind::Internal, "invalid argument index".into())
                    })? = value;
            }
            Instruction::LoadReturn => {
                // сохраняем последний вызов функции в текущую ячейку
                let value = frames[frame_index].last_return;
                frames[frame_index].tape.set(value);
            }
        }
        pc += 1;
    }

    // пишем в output
    output.flush().map_err(|_| RuntimeError {
        pc,
        kind: RuntimeErrorKind::Io,
        message: "flush failed".into(),
    })
}
