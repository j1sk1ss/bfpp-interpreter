pub mod tape; // объявляем публичные модули-файлы
pub mod vm;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    Add(i32),
    Move(i32),
    Input,
    Output,
    JumpIfZero(usize),
    JumpIfNonzero(usize),
    Zero,
    Jump(usize),
    Call(usize),
    ReturnOrHalt,
    LoadArg(u8),
    StoreArg(u8),
    LoadReturn,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    pub instructions: Vec<Instruction>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompileError {
    pub offset: usize,
    pub message: String,
}

pub fn compile_bf(source: &[u8]) -> Result<Program, CompileError> {
    compile(source, false)
}

pub fn compile_bfpp(source: &[u8]) -> Result<Program, CompileError> {
    compile(source, true)
}

// в source будут сырые байты программы
fn compile(source: &[u8], extensions: bool) -> Result<Program, CompileError> {
    let mut instructions = Vec::new();
    let mut loops = Vec::new();
    let mut labels = [None; 26];
    let mut patches = Vec::new();
    let mut offset = 0;
    let mut in_comment = false;

    while offset < source.len() {
        // обработка комментария
        if extensions && source[offset] == b'/' {
            // b значит байт, то есть u8 число, которым представляется символ /
            in_comment = !in_comment;
            offset += 1;
            continue;
        }
        if in_comment {
            offset += 1;
            continue;
        }
        match source[offset] {
            b'+' | b'-' | b'>' | b'<' => {
                // тип операции: изменение ячейки или перемещение
                let arithmetic = matches!(source[offset], b'+' | b'-');
                let mut amount: i32 = 0;
                while offset < source.len() {
                    let delta = match (arithmetic, source[offset]) {
                        (true, b'+') | (false, b'>') => 1,
                        (true, b'-') | (false, b'<') => -1,
                        _ => break,
                    };
                    if let Some(next) = amount.checked_add(delta) {
                        // обработка переполнения
                        amount = next; // обновляем наш счетчик
                        offset += 1; // и сдвигаем каретку
                    } else {
                        break;
                    }
                }
                // исполняем соответствующую инструкцию
                if amount != 0 {
                    instructions.push(if arithmetic {
                        Instruction::Add(amount)
                    } else {
                        Instruction::Move(amount)
                    });
                }
                continue;
            }
            b',' => instructions.push(Instruction::Input), // Считать один символ ввода в текущую ячейку
            b'.' => instructions.push(Instruction::Output), // Вывести значение текущей ячейки как символ
            b'[' => {
                instructions.push(Instruction::JumpIfZero(0)); // временно ставим 0, так как не знаем, куда переходить
                loops.push(instructions.len() - 1); // пишем в стек индекс только что добавленной инструкции
            }
            b']' => {
                // достаем запомненный индекс открывающей скобки
                let open = loops.pop().ok_or(CompileError {
                    offset,
                    message: format!("unmatched closing bracket at byte {offset}"),
                })?;
                instructions.push(Instruction::JumpIfNonzero(open + 1)); // добавляем закрывающую скобку
                instructions[open] = Instruction::JumpIfZero(instructions.len());
                // обновляем открывающую скобку: куда будем прыгать
            }
            b'*' if extensions => instructions.push(Instruction::Zero), // обнулить текущую ячейку
            b'!' if extensions => instructions.push(Instruction::ReturnOrHalt), // сделать возврат функции
            b'$' if extensions => instructions.push(Instruction::LoadReturn), // Загрузить возвращаемое значение последнего вызова функции в текущую ячейку.
            // матчим ^ или & и сохраняем в переменную command
            // "перейти к метке" или "вызвать метку как функцию"
            command @ (b'^' | b'&') if extensions => {
                let label = source.get(offset + 1).copied(); // достаем лейбл метки
                if !label.is_some_and(|byte| byte.is_ascii_lowercase()) {
                    return Err(CompileError {
                        offset,
                        message: format!("'{}' must be followed by a label a-z", command as char),
                    });
                }
                let label = label.unwrap() - b'a';
                // в патче запоминаем, что для инструкции перехода на метку мы еше не знаем адрес
                patches.push((instructions.len(), label));
                instructions.push(if command == b'^' {
                    Instruction::Jump(0)
                } else {
                    Instruction::Call(0)
                });
                offset += 1;
            }
            // Загрузить N-й аргумент функции в текущую ячейку
            b'#' if extensions => {
                // достаем номер аргумента функции
                let argument = match source.get(offset + 1) {
                    Some(argument) if argument.is_ascii_digit() => argument - b'0',
                    _ => {
                        return Err(CompileError {
                            offset,
                            message: "'#' must be followed by an argument index 0-9".into(),
                        })
                    }
                };
                instructions.push(Instruction::LoadArg(argument));
                offset += 1;
            }
            // Сохранить значения текущей ячейки в аргумент функции с номером N
            digit @ b'0'..=b'9' if extensions => {
                instructions.push(Instruction::StoreArg(digit - b'0'));
            }
            // запоминаем, на какую инструкцию указывает каждая метка
            label @ b'a'..=b'z' if extensions => {
                labels[usize::from(label - b'a')].get_or_insert(instructions.len());
            }
            _ => {}
        }
        offset += 1;
    }

    if in_comment {
        return Err(CompileError {
            offset: source.len(),
            message: "unterminated '/' comment".into(),
        });
    }
    if !loops.is_empty() {
        return Err(CompileError {
            offset: source.len(),
            message: "unmatched opening bracket".into(),
        });
    }

    // для каждой инструкции из патча находим, на какую инструкцию указывает соответствующий лейбл
    for (index, label) in patches {
        // ok_or_else превращает Option в Result
        // Some(value) -> Ok(value)
        // None -> Err(...)
        let target = labels[usize::from(label)].ok_or_else(|| CompileError {
            offset: 0,
            message: format!("undefined label '{}'", (label + b'a') as char),
        })?;
        instructions[index] = match instructions[index] {
            Instruction::Jump(_) => Instruction::Jump(target),
            Instruction::Call(_) => Instruction::Call(target),
            _ => {
                return Err(CompileError {
                    offset: 0,
                    message: "invalid label reference".into(), // конвертируем &str в String
                });
            }
        };
    }

    Ok(Program { instructions })
}
