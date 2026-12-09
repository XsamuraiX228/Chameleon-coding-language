use std::fmt;

// Color constants
const RED: &str = "\x1b[1;31m"; // bold red — headline and ^
const BLUE: &str = "\x1b[1;34m"; // bold blue — -->, line numbers and |
const GREEN: &str = "\x1b[1;32m"; // bold greeen — = help:
const BOLD: &str = "\x1b[1m"; // bold white — err_message
const RESET: &str = "\x1b[0m"; // reset the color

#[derive(Debug)]
pub enum ErrorKind {
    Dialect,
    Lexical,
    Syntax,
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let err_prefix = match *self {
            ErrorKind::Dialect => "Dialect Error",
            ErrorKind::Lexical => "Lexical Error",
            ErrorKind::Syntax => "Syntax Error",
        };

        write!(f, "{}", err_prefix)
    }
}

#[derive(Debug)]
pub struct ErrorHandler {
    err_type: ErrorKind,
    err_line: usize,
    err_col: usize,
    err_message: String,
    expected: Option<String>,
    err_len: usize,
}

impl ErrorHandler {
    pub fn render(&self, source: &str) -> String {
        let code_line = source
            .lines()
            .nth(self.err_line.saturating_sub(1))
            .unwrap_or("");
        let num = self.err_line.to_string();
        let pad = " ".repeat(num.len());

        let indent: String = code_line
            .chars()
            .take(self.err_col.saturating_sub(1))
            .map(|c| if c == '\t' { '\t' } else { ' ' })
            .collect();
        let carets = "^".repeat(self.err_len.max(1));

        let mut out = String::new();
        out += &format!(
            "{RED}{}:{RESET} {BOLD}{}{RESET}\n",
            self.err_type, self.err_message
        );
        out += &format!(
            " {pad}{BLUE}-->{RESET} {}:{}\n",
            self.err_line, self.err_col
        );
        out += &format!(" {pad} {BLUE}|{RESET}\n");
        out += &format!("{BLUE}{num}  |{RESET} {code_line}\n");
        out += &format!(" {pad} {BLUE}|{RESET} {indent}{RED}{carets}{RESET}");

        if let Some(exp) = &self.expected {
            out += &format!("\n {pad} {BLUE}={RESET} {GREEN}help:{RESET} expected {exp}");
        }
        out
    }
    pub fn new(
        err_type: ErrorKind,
        err_message: impl Into<String>,
        err_line: usize,
        err_col: usize,
        expected: Option<String>,
        err_len: usize,
    ) -> Self {
        Self {
            err_type,
            err_line,
            err_col,
            err_message: err_message.into(),
            expected,
            err_len,
        }
    }
}
