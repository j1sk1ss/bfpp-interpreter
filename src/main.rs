use std::{env, fs, io, process::ExitCode};

fn usage() -> ExitCode {
    let name = env::args().next().unwrap_or_default();
    eprintln!("Usage: {name} [--dialect=bf|bfpp] [--tape=fixed|grow] <file>");
    eprintln!("  fixed: 30000 cells");
    eprintln!("  grow : starts at 1024 cells, grows up to 1 MiB");
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let mut dialect = String::from("bfpp");
    let mut tape = String::from("grow");
    let mut path = None;

    for arg in env::args().skip(1) {
        if let Some(value) = arg.strip_prefix("--dialect=") {
            dialect = value.to_string();
        } else if let Some(value) = arg.strip_prefix("--tape=") {
            tape = value.to_string();
        } else if arg.starts_with('-') || path.is_some() {
            return usage();
        } else {
            path = Some(arg);
        }
    }

    let Some(path) = path else {
        return usage();
    };
    let source = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(err) => {
            eprintln!("cannot read '{path}': {err}");
            return ExitCode::FAILURE;
        }
    };

    match bfpp::run(
        &source,
        &dialect,
        &tape,
        io::stdin().lock(),
        io::stdout().lock(),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}
