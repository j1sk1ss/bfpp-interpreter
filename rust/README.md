# Rust-версия BFPP

### Часть 1. Компилятор. 

Находится в `rust/src/lib.rs` 

Он парсит инстркуции языка BF или BF++ 

Вход = массив байт `[u8]` 

Выход: готовый массив инструкций 

```rust
pub struct Program {
    pub instructions: Vec<Instruction>,
}
```

### Часть 2. Лента памяти 

Находится в `rust/src/tape.rs` 

Умеет изменять значение текущей ячейки, возвращать значение текущей ячейки, перемещаться на другую ячейкую. 

Лента состоит из байтовых ячеек. `Fixed` содержит 30 000 ячеек, `Grow` начинается с 1 024 и растёт до 1 048 576 ячеек. При выходе за границы возвращается ошибка. 

### Часть 3. Виртульная машина 

Находится в `rust/src/vm.rs` 

Выполняет инструкции компилятора и хранит ленту в памяти. 

`vm::run` выполняет программу с выбранной лентой (фреймом) и потоками ввода-вывода. Каждый вызов функции получает отдельную ленту и хранит аргументы и последнее возвращённое значение. 

### Часть 4. CLI-инструмент 

Находится в `rust/src/main.rs` 

Сборка и запуск:

```sh
cargo +stable build --locked --release --bin bfpp
./target/release/bfpp [--dialect=bf|bfpp] [--tape=fixed|grow] <file>
```

Например: `./target/release/bfpp examples/function.bfpp`.

По умолчанию используются диалект `bfpp` и лента `grow`.

Коды завершения: `0` — успех, `1` — ошибка программы или файла, `2` — неверные аргументы. 

Запуск тестов: 

```bash
# 51 программа BF++
python3 -B tests/run_bfpp_tests.py -- ./target/release/bfpp

# 15 сценариев CLI
python3 -B tests/test_cli.py ./target/release/bfpp

# 9 тестов runner
TMPDIR=/private/tmp python3 -B -m unittest discover -s tests -p test_bfpp_runner.py
```


