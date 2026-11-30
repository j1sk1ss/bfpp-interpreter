mod compiler;
mod program;
mod tape;
mod vm;

use std::{env, fs, path::PathBuf, process::ExitCode};

use compiler::Dialect;
use tape::TapeKind;

struct Args {
    path: PathBuf,
    dialect: String,
    tape: String,
}

fn parse_args() -> Option<Args> {
    let mut path = None;
    let mut dialect = String::from("bfpp");
    let mut tape = String::from("grow");

    for arg in env::args_os().skip(1) {
        let text = arg.to_string_lossy();
        if let Some(value) = text.strip_prefix("--dialect=") {
            dialect = value.to_owned();
        } else if let Some(value) = text.strip_prefix("--tape=") {
            tape = value.to_owned();
        } else if text.starts_with('-') || path.is_some() {
            return None;
        } else {
            path = Some(PathBuf::from(arg));
        }
    }

    Some(Args {
        path: path?,
        dialect,
        tape,
    })
}

fn run(args: Args) -> Result<(), String> {
    let source = fs::read(&args.path)
        .map_err(|error| format!("cannot read '{}': {error}", args.path.display()))?;
    let dialect = match args.dialect.as_str() {
        "bf" => Dialect::Bf,
        "bfpp" => Dialect::Bfpp,
        value => return Err(format!("unknown dialect: {value}")),
    };
    let program = compiler::compile(&source, dialect)?;
    let tape = match args.tape.as_str() {
        "fixed" => TapeKind::Fixed,
        "grow" => TapeKind::Grow,
        value => return Err(format!("unknown tape: {value}")),
    };

    vm::execute(&program, tape)
}

fn main() -> ExitCode {
    let Some(args) = parse_args() else {
        let command = env::args_os().next().unwrap_or_default();
        eprintln!(
            "Usage: {} [--dialect=bf|bfpp] [--tape=fixed|grow] <file>",
            command.to_string_lossy()
        );
        eprintln!("  fixed: 30000 cells");
        eprintln!("  grow : starts at 1024 cells, grows up to 1 MiB");
        return ExitCode::from(2);
    };

    if let Err(error) = run(args) {
        eprintln!("{error}");
        return ExitCode::from(1);
    }

    ExitCode::SUCCESS
}
