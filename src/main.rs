use basic_lexer::io::scanner::scan;
use basic_lexer::run_rvmpipeline;
use std::fs;
fn main() -> Result<(), String> {
    let files = scan("examples").map_err(|e| format!("Couldn't read dir 'examples': {e}"))?;

    if files.is_empty() {
        return Err("No .cham files found in folder 'examples'".to_string());
    }

    for path in &files {
        let code = fs::read_to_string(path)
            .map_err(|e| format!("Couldn't read {}: {e}", path.display()))?;
        if let Err(t) = run_rvmpipeline(&code) {
            eprintln!("{t}");
            std::process::exit(1);
        }
    }
    Ok(())
}
