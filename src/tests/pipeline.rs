use std::path::PathBuf;

use crate::frontend::lexer::Lexer;
use crate::frontend::vm::compiler::bparser::Bparser;
use crate::run_rvmpipeline;

/// Результат компиляции: байткод main + байткод каждой функции.
/// Именно это сравниваем между старым и новым парсером.
#[derive(Debug, PartialEq)]
struct Compiled {
    main: Vec<u8>,
    functions: Vec<Vec<u8>>,
}

fn compile_old(code: &str) -> Result<Compiled, String> {
    let mut lexer = Lexer::new(code).map_err(|e| e.render(code))?;
    let (tokens, cfg) = lexer.tokenizer().map_err(|errs| {
        errs.into_iter()
            .map(|e| e.render(code))
            .collect::<Vec<_>>()
            .join("\n\n")
    })?;
    let mut parser = Bparser::new(tokens, cfg);
    let main = parser.start_byteparsing().map_err(|errs| {
        errs.into_iter()
            .map(|e| e.render(code))
            .collect::<Vec<_>>()
            .join("\n\n")
    })?;
    let functions = parser
        .function_list
        .iter()
        .map(|f| f.function_bc.clone())
        .collect();
    Ok(Compiled { main, functions })
}

/// TODO: когда появится новый Parser+Codegen, заменить тело на новый путь.
/// Пока делегирует в старый, чтобы структура дифференциального теста была готова.
fn compile_new(code: &str) -> Result<Compiled, String> {
    compile_old(code)
}

fn fixture_dir(sub: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src/tests/fixtures")
        .join(sub)
}

fn fixture_names(sub: &str) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(fixture_dir(sub))
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".cham"))
        .collect();
    names.sort();
    names
}

fn load(sub: &str, name: &str) -> String {
    std::fs::read_to_string(fixture_dir(sub).join(name)).unwrap()
}

/// Известные расхождения семантики: старый парсер принимает, новый (по плану v2) должен отклонять.
const KNOWN_DIVERGENCES: &[&str] = &["bad03_if_int_condition.cham"];

#[test]
fn valid_fixtures_compile_identically_old_and_new() {
    for name in fixture_names("valid") {
        let code = load("valid", &name);
        let old = compile_old(&code)
            .unwrap_or_else(|e| panic!("{name}: old parser rejected valid fixture:\n{e}"));
        let new = compile_new(&code)
            .unwrap_or_else(|e| panic!("{name}: new parser rejected valid fixture:\n{e}"));
        assert_eq!(
            old, new,
            "{name}: bytecode differs between old and new parser"
        );
        assert!(!old.main.is_empty(), "{name}: empty bytecode");
    }
}

#[test]
fn valid_fixtures_run() {
    for name in fixture_names("valid") {
        let code = load("valid", &name);
        assert!(run_rvmpipeline(&code).is_ok(), "{name}: pipeline failed");
    }
}

#[test]
fn invalid_fixtures_rejected_by_both() {
    for name in fixture_names("invalid") {
        if KNOWN_DIVERGENCES.contains(&name.as_str()) {
            continue;
        }
        let code = load("invalid", &name);
        assert!(
            compile_old(&code).is_err(),
            "{name}: old parser accepted invalid fixture"
        );
        assert!(
            compile_new(&code).is_err(),
            "{name}: new parser accepted invalid fixture"
        );
    }
}

/// Регрессия на FSub (token.rs: Minus => FPow): в байткоде должна быть 0x0C, а не 0x10.
#[test]
fn float_subtraction_uses_fsub_opcode() {
    let code = load("valid", "07_float_sub.cham");
    let compiled = compile_old(&code).unwrap();
    assert!(
        compiled.main.windows(1).any(|w| w[0] == 0x0C),
        "07_float_sub.cham: FSub (0x0C) not found in bytecode"
    );
}

#[test]
#[ignore = "known divergence: old parser does not type-check if condition, new codegen must reject"]
fn if_int_condition_rejected_by_new() {
    let code = load("invalid", "bad03_if_int_condition.cham");
    assert!(compile_new(&code).is_err());
}
