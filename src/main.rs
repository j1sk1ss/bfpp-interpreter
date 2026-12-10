mod compiler;
mod machine;

use machine::TapeKind;
use std::{env, fs, io, path::PathBuf, process::ExitCode};

fn interpret(path: PathBuf, dialect: &str, tape: &str) -> Result<(), String> {
    let source = fs::read(&path).map_err(|e| format!("cannot read '{}': {e}", path.display()))?;
    let extended = match dialect {
        "bf" => false,
        "bfpp" => true,
        _ => return Err(format!("unknown dialect: {dialect}")),
    };
    let code = compiler::compile(&source, extended)?;
    let kind = match tape {
        "fixed" => TapeKind::Fixed,
        "grow" => TapeKind::Grow,
        _ => return Err(format!("unknown tape: {tape}")),
    };
    machine::run(&code, kind, io::stdin().lock(), io::stdout().lock())
}

fn usage() -> ExitCode {
    eprintln!("Usage: bfpp [--dialect=bf|bfpp] [--tape=fixed|grow] <file>");
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let mut dialect = String::from("bfpp");
    let mut tape = String::from("grow");
    let mut path = None;
    for arg in env::args_os().skip(1) {
        let text = arg.to_string_lossy();
        if let Some(value) = text.strip_prefix("--dialect=") {
            dialect = value.to_string();
        } else if let Some(value) = text.strip_prefix("--tape=") {
            tape = value.to_string();
        } else if text.starts_with('-') || path.is_some() {
            return usage();
        } else {
            path = Some(PathBuf::from(arg));
        }
    }
    let Some(path) = path else { return usage() };
    match interpret(path, &dialect, &tape) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
