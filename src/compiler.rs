#[derive(Clone, Copy)]
pub enum Instruction {
    Add(u8),
    Move(isize),
    Input,
    Output,
    IfZero(usize),
    IfNonzero(usize),
    Jump(usize),
    Call(usize),
    Return,
    LoadReturn,
    StoreArg(usize),
    LoadArg(usize),
    Clear,
}

fn syntax(offset: usize, message: &str) -> String {
    format!("compile error [bf_err_syntax] at {offset}: {message}")
}

pub fn compile(source: &[u8], extended: bool) -> Result<Vec<Instruction>, String> {
    use Instruction::*;
    let mut code = Vec::new();
    let mut loops = Vec::new();
    let mut labels = [None; 26];
    let mut references = Vec::new();
    let mut i = 0;
    while i < source.len() {
        let byte = source[i];
        let instruction = match byte {
            b'+' | b'-' | b'<' | b'>' => {
                let moving = matches!(byte, b'<' | b'>');
                let (plus, minus) = if moving { (b'>', b'<') } else { (b'+', b'-') };
                let mut delta: isize = 0;
                while i < source.len() && (source[i] == plus || source[i] == minus) {
                    delta += if source[i] == plus { 1 } else { -1 };
                    i += 1;
                }
                if delta != 0 {
                    code.push(if moving {
                        Move(delta)
                    } else {
                        Add(delta as u8)
                    });
                }
                continue;
            }
            b',' => Input,
            b'.' => Output,
            b'[' => {
                loops.push(code.len());
                IfZero(0)
            }
            b']' => {
                let open = loops
                    .pop()
                    .ok_or_else(|| syntax(i, "unmatched closing bracket"))?;
                code[open] = IfZero(code.len() + 1);
                IfNonzero(open + 1)
            }
            b'/' if extended => {
                i += 1;
                while i < source.len() && source[i] != b'/' {
                    i += 1;
                }
                if i == source.len() {
                    return Err(syntax(i, "unterminated '/' comment"));
                }
                i += 1;
                continue;
            }
            b'^' | b'&' if extended => {
                let Some(&label) = source.get(i + 1).filter(|c| c.is_ascii_lowercase()) else {
                    return Err(syntax(
                        i,
                        &format!("'{}' must be followed by a label a-z", char::from(byte)),
                    ));
                };
                references.push((code.len(), label));
                i += 1;
                if byte == b'^' {
                    Jump(0)
                } else {
                    Call(0)
                }
            }
            b'a'..=b'z' if extended => {
                labels[(byte - b'a') as usize].get_or_insert(code.len());
                i += 1;
                continue;
            }
            b'#' if extended => {
                let Some(&digit) = source.get(i + 1).filter(|c| c.is_ascii_digit()) else {
                    return Err(syntax(i, "'#' must be followed by an argument index 0-9"));
                };
                i += 1;
                LoadArg((digit - b'0') as usize)
            }
            b'0'..=b'9' if extended => StoreArg((byte - b'0') as usize),
            b'$' if extended => LoadReturn,
            b'!' if extended => Return,
            b'*' if extended => Clear,
            _ => {
                i += 1;
                continue;
            }
        };
        code.push(instruction);
        i += 1;
    }
    if !loops.is_empty() {
        return Err(syntax(i, "unmatched opening bracket"));
    }
    for (index, label) in references {
        let target = labels[(label - b'a') as usize]
            .ok_or_else(|| syntax(0, &format!("undefined label '{}'", char::from(label))))?;
        code[index] = match code[index] {
            Jump(_) => Jump(target),
            _ => Call(target),
        };
    }
    Ok(code)
}
