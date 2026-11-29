use std::ffi::OsString;
use std::process::ExitCode;

// bfpp — имя пакета (package) из Cargo.toml. То есть Cargo собирает библиотеку из rust/src/lib.rs и автоматически делает её доступной бинарнику
use bfpp::tape::TapeKind;
use bfpp::vm::{self, RuntimeErrorKind};
use bfpp::{compile_bf, compile_bfpp};

fn usage(program: &str) {
    // eprintln! = вывод в стандартный поток ошибок (stderr)
    // выводим подсказки для запуска
    eprintln!("Usage: {program} [--dialect=bf|bfpp] [--tape=fixed|grow] <file>");
    eprintln!("  fixed: 30000 cells\n  grow : starts at 1024 cells, grows up to 1 MiB");
}

fn main() -> ExitCode {
    let mut arguments = std::env::args_os();
    let program_name = arguments.next().unwrap_or_else(|| OsString::from("bfpp"));
    let mut dialect = String::from("bfpp");
    let mut tape = String::from("grow");
    let mut path = None;

    // парсим аргументы командной строки: диалект, тип tape и путь к исходному файлу программы path
    for argument in arguments {
        let text = argument.to_string_lossy(); // преобразует OsString в текст UTF-8
        if let Some(value) = text.strip_prefix("--dialect=") {
            dialect = value.to_owned();
        } else if let Some(value) = text.strip_prefix("--tape=") {
            tape = value.to_owned();
        } else if text.starts_with('-') || path.is_some() {
            // is_some() делает проверку, не сохранен ли уже path
            usage(&program_name.to_string_lossy());
            return ExitCode::from(2); // вернуть код со значением 2 ("неверная форма команды")
        } else {
            path = Some(argument);
        }
    }

    let Some(path) = path else {
        usage(&program_name.to_string_lossy());
        return ExitCode::from(2);
    };
    // читает файл с исходной командой и возвращает Result<Vec<u8>, io::Error>
    let source = match std::fs::read(&path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("cannot read '{}': {error}", path.to_string_lossy());
            return ExitCode::FAILURE;
        }
    };
    // результат компиляции в зависимости от диалекта. Возвращает тип Result<Program, CompileError>
    let result = match dialect.as_str() {
        "bf" => compile_bf(&source),
        "bfpp" => compile_bfpp(&source),
        _ => {
            eprintln!("unknown dialect: {dialect}");
            return ExitCode::FAILURE;
        }
    };
    // Достаем тип Program из результата компиляции
    let program = match result {
        Ok(program) => program,
        Err(error) => {
            eprintln!(
                "compile error [bf_err_syntax] at {}: {}",
                error.offset, error.message
            );
            return ExitCode::FAILURE;
        }
    };
    // парсим tape_kind
    let tape_kind = match tape.as_str() {
        "fixed" => TapeKind::Fixed,
        "grow" => TapeKind::Grow,
        _ => {
            eprintln!("unknown tape: {tape}");
            return ExitCode::FAILURE;
        }
    };

    // запускаем программу
    if let Err(error) = vm::run(
        &program,
        tape_kind,
        &mut std::io::stdin().lock(),
        &mut std::io::stdout().lock(),
    ) {
        let status = match error.kind {
            RuntimeErrorKind::TapeBounds => "bf_err_tape_bounds",
            RuntimeErrorKind::CallDepth => "bf_err_call_depth",
            RuntimeErrorKind::Io => "bf_err_io",
            RuntimeErrorKind::Internal => "bf_err_internal",
        };
        eprintln!(
            "runtime error [{status}] at pc={}: {}",
            error.pc, error.message
        );
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
