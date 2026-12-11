use crate::{
    frontend::lexer::{Lexer, debug_tokens},
    frontend::vm::{compiler::bparser::Bparser, executor::vrmachine::VirtualMachine},
};
pub mod diagnostic;
pub mod dialect;
pub mod frontend;
pub mod io;
pub mod tests;

/// VM Machine
/// Run the code (Preprocessor -> Lexer -> Compiler -> Executor)
pub fn run_rvmpipeline(raw_code: &str) -> Result<(), String> {
    let mut lexer = Lexer::new(raw_code).map_err(|e| e.render(raw_code))?;
    let (tokens, cfg) = lexer.tokenizer().map_err(|errs| {
        errs.into_iter()
            .map(|e| e.render(raw_code))
            .collect::<Vec<_>>()
            .join("\n\n")
    })?;
    debug_tokens(&tokens);

    let mut parser = Bparser::new(tokens, cfg);
    let raw_bytecode = parser.start_byteparsing().map_err(|errs| {
        errs.into_iter()
            .map(|e| e.render(raw_code))
            .collect::<Vec<_>>()
            .join("\n\n")
    })?;
    parser.debug_dump();
    // fs::write("program.bin", &raw_bytecode).expect("Failed to write bytecode");
    let mut vm = VirtualMachine::new(raw_bytecode, parser.function_list);
    vm.run_bytecode()?;

    Ok(())
}
