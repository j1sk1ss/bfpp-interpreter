pub enum Command {
    Add(u8),
    Move(isize),
    Input,
    Output,
    LoopStart(usize),
    LoopEnd(usize),
    Clear,
    Jump(usize),
    Call(usize),
    Return,
    LoadReturn,
    LoadArg(usize),
    StoreArg(usize),
}

fn syntax_error(offset: usize, message: &str) -> String {
    format!("compile error [bf_err_syntax] at {offset}: {message}")
}

fn count_run(source: &[u8], i: &mut usize, plus: u8, minus: u8) -> isize {
    let mut amount = 0;
    while *i < source.len() {
        let c = source[*i];
        if c == plus {
            amount += 1;
        } else if c == minus {
            amount -= 1;
        } else {
            break;
        }
        *i += 1;
    }
    amount
}

pub fn compile(source: &[u8], bfpp: bool) -> Result<Vec<Command>, String> {
    let mut code = Vec::new();
    let mut loops = Vec::new();
    let mut labels = [None; 26];
    let mut jumps = Vec::new();
    let mut i = 0;

    while i < source.len() {
        let c = source[i];
        match c {
            b'+' | b'-' => {
                let amount = count_run(source, &mut i, b'+', b'-');
                if amount != 0 {
                    code.push(Command::Add(amount as u8));
                }
                continue;
            }
            b'>' | b'<' => {
                let amount = count_run(source, &mut i, b'>', b'<');
                if amount != 0 {
                    code.push(Command::Move(amount));
                }
                continue;
            }
            b',' => code.push(Command::Input),
            b'.' => code.push(Command::Output),
            b'[' => {
                loops.push(code.len());
                code.push(Command::LoopStart(0));
            }
            b']' => {
                let Some(start) = loops.pop() else {
                    return Err(syntax_error(
                        i,
                        &format!("unmatched closing bracket at byte {i}"),
                    ));
                };
                code.push(Command::LoopEnd(start + 1));
                code[start] = Command::LoopStart(code.len());
            }
            _ if !bfpp => {}
            b'/' => {
                i += 1;
                while i < source.len() && source[i] != b'/' {
                    i += 1;
                }
                if i == source.len() {
                    return Err(syntax_error(i, "unterminated '/' comment"));
                }
            }
            b'*' => code.push(Command::Clear),
            b'!' => code.push(Command::Return),
            b'$' => code.push(Command::LoadReturn),
            b'0'..=b'9' => code.push(Command::StoreArg((c - b'0') as usize)),
            b'#' => {
                if i + 1 == source.len() || !source[i + 1].is_ascii_digit() {
                    return Err(syntax_error(
                        i,
                        "'#' must be followed by an argument index 0-9",
                    ));
                }
                i += 1;
                code.push(Command::LoadArg((source[i] - b'0') as usize));
            }
            b'a'..=b'z' => {
                labels[(c - b'a') as usize].get_or_insert(code.len());
            }
            b'^' | b'&' => {
                if i + 1 == source.len() || !source[i + 1].is_ascii_lowercase() {
                    return Err(syntax_error(
                        i,
                        &format!("'{}' must be followed by a label a-z", c as char),
                    ));
                }
                i += 1;
                jumps.push((code.len(), c, source[i]));
                code.push(Command::Jump(0));
            }
            _ => {}
        }
        i += 1;
    }

    if !loops.is_empty() {
        return Err(syntax_error(source.len(), "unmatched opening bracket"));
    }
    for (index, command, label) in jumps {
        let Some(target) = labels[(label - b'a') as usize] else {
            return Err(syntax_error(
                0,
                &format!("undefined label '{}'", label as char),
            ));
        };
        code[index] = if command == b'&' {
            Command::Call(target)
        } else {
            Command::Jump(target)
        };
    }
    Ok(code)
}
