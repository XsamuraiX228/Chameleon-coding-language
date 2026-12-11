# Chameleon

A compiled educational programming language written in **Rust**, powered by a stack-based virtual machine (VM) and switchable multi-language syntax dialects. Code can be written in English, Russian or Japanese out of the box — and you can create your own dialect map in any human-spoken language (or even emoji) in `src/dialect.rs`, while compiling to the exact same bytecode.

> **Status:** Active development. Core compilation, functions, recursion, and loops work, though bugs and incomplete features remain.

## Dialect Syntax Technology

Chameleon decouples **surface syntax** from **compiler semantics** via `SyntaxDict` (`src/dialect.rs`):

1. **`#mode` directive** — `get_dialect` inspects line 1:

   - `#mode "Russian"` or `#mode "Japanese"` loads that dictionary and starts lexer line tracking at line `2` so error coordinates match the original file.

   - Omitting `#mode` (or using `#mode "English"`) defaults to English.

   - An unknown dialect aborts immediately with a `Dialect Error`.

2. **Unified internal tokens** — Each dialect maps localized strings into shared enums (`KeyWordType`, `FuncKeyWord`, `VarType`, `bool`).

3. **Language-agnostic backend** — The Unicode lexer (`char_indices()`, `is_alphabetic()`) normalizes keywords into internal `Token` values, leaving `Bparser` and `VirtualMachine` completely independent of the source language.

4. **Localized error hints (parser only, for now)** — `SyntaxDict::get_kw_word` resolves expected keywords in the active dialect for `= help:` diagnostics in the parser (`hard_expect`); other diagnostics are still English-only.

### Dialect Keyword Reference

| Feature         | English (default)                | Russian (`#mode "Russian"`)        | Japanese (`#mode "Japanese"`)       |
| --------------- | -------------------------------- | ---------------------------------- | ----------------------------------- |
| Variable        | `let`                            | `пусть`                            | `代入`                              |
| Print / Println | `print` / `println`              | `печать` / `печатьнс`              | `表示` / —                          |
| Input           | `input`                          | `ввод`                             | `入力`                              |
| Conditionals    | `if` / `then` / `else` / `end`   | `если` / `то` / `иначе` / `стоп`   | `もし` / `ならば` / `違う` / `終了` |
| While loop      | `while` / `wend`                 | `пока` / `конец_пока`              | `間` / `繰り返す`                   |
| For loop        | `for` / `to` / `step` / `next`   | `для` / `до` / `шаг` / `следующий` | `為` / `まで` / `歩数` / `次`       |
| Logic           | `and` / `or` / `not`             | `и` / `или` / `не`                 | —                                   |
| Functions       | `fn` / `return`                  | `функция` / `вернуть`              | —                                   |
| Types           | `int`, `float`, `bool`, `string` | `цел`, `вещ`, `бул`, `строка`      | `INT`, `FLOAT`, `BOOL`, `STRING`    |
| Booleans        | `true`, `false`                  | `правда`, `ложь`                   | `true`, `false`                     |

_Note: Japanese currently covers core control flow, I/O, loops, and math functions (`SIN`, `COS`, `ABS`, `SQRT`, `RANDOM`, `MIN`, `MAX`); `fn`, `return`, `println`, and logical operators are not mapped yet._

## Examples

### English

```text
#mode "English"

fn F(n: int) -> int {
    if n < 20 then
        return n
    else
        let k = F(n - 3)
        let j = F(n - 5)
        return k * j
    end
}

let result = F(21)
println(result)
```

### Russian

```text
#mode "Russian"

функция Сумма(а: цел, б: цел) -> цел {
    вернуть а + б
}

пусть итог = Сумма(10, 32)
печатьнс(итог)
```

### Japanese

```text
#mode "Japanese"

代入 x = 15
もし x > 10 ならば
    表示(x)
違う
    表示(0)
終了
```

## Pipeline Architecture

`run_rvmpipeline` (`src/lib.rs`) executes four stages:

1. **Lexer (`src/frontend/lexer.rs`, with `lexer/lexer_helpers.rs` and `lexer/lexer_utils.rs`)** — Emits `SpannedToken` with `(line, col, len)`. Collects all lexical errors in one pass and halts before parsing if any occur.

2. **Bytecode Compiler (`src/frontend/vm/compiler/`)** — Single-pass `Bparser` using Pratt parsing (`pratt_algorithm.rs`), compile-time type checking, jump backpatching, serialization of constants and main bytecode to `Vec<u8>` (user functions are passed to the VM separately via `function_list`), and error recovery (`synchronize`).

3. **VM (`src/frontend/vm/executor/`)** — Stack-based `VirtualMachine` with a constant pool, string interning, and a `CallFrame` stack.

4. **Diagnostics (`src/diagnostic/error_diangostic.rs`)** — `ErrorHandler::render` outputs ANSI-colored errors with `^^^` spans and `= help:` hints.

## Build & Run

Requires **Rust** (`edition = "2024"`).

```bash
git clone https://github.com/XsamuraiX228/Chameleon-coding-language.git
cd Chameleon-coding-language
cargo run
```

`src/main.rs` scans `examples/` and runs every `.cham` file in sorted order, stopping at the first error.
