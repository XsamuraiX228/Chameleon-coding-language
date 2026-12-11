use crate::diagnostic::error_diangostic::{ErrorHandler, ErrorKind};
use crate::frontend::token::{Literal, OpType, Token, VarType};

use super::bparser::Bparser;
use super::types::{Constants, DataType, VarInfo};

impl<'a> Bparser<'a> {
    pub(super) fn peek_token(&mut self) -> Option<&Token<'a>> {
        self.lexer.peek().map(|spanned| &spanned.token)
    }

    pub(super) fn next_token(&mut self) -> Option<Token<'a>> {
        let next_token = self.lexer.next()?;
        self.current_line = next_token.current_line;
        self.current_col = next_token.current_col;
        self.current_len = next_token.len;
        Some(next_token.token)
    }

    pub(super) fn peek_span(&mut self) -> (usize, usize, usize) {
        match self.lexer.peek() {
            Some(spanned) if !matches!(spanned.token, Token::EOF | Token::Newline) => {
                (spanned.current_line, spanned.current_col, spanned.len)
            }
            Some(spanned) => (spanned.current_line, spanned.current_col, 1),
            None => (self.current_line, self.current_col + self.current_len, 1),
        }
    }

    pub(super) fn add_constant(&mut self, value: Constants) -> u16 {
        if let Some(index) = self.constants.iter().position(|c| *c == value) {
            return index as u16;
        }
        self.constants.push(value);
        (self.constants.len() - 1) as u16
    }

    pub(super) fn add_variable(&mut self, value: &'a str, data_type: DataType) -> u16 {
        if let Some(index) = self.variables.iter().position(|c| c.name == value) {
            self.variables[index].data_type = data_type;
            return index as u16;
        }
        self.variables.push(VarInfo {
            name: value,
            data_type,
        });
        (self.variables.len() - 1) as u16
    }

    pub(super) fn find_variable(&self, name: &str) -> Result<u16, ErrorHandler> {
        if let Some(index) = self.variables.iter().position(|v| v.name == name) {
            Ok(index as u16)
        } else {
            Err(ErrorHandler::new(
                ErrorKind::Syntax,
                format!("Undeclared variable '{}'", name),
                self.current_line,
                self.current_col,
                None,
                self.current_len,
            ))
        }
    }

    pub(super) fn find_function(&self, name: &str) -> Result<usize, ErrorHandler> {
        if let Some(&id) = self.function_regestry.get(name) {
            Ok(id)
        } else {
            Err(ErrorHandler::new(
                ErrorKind::Syntax,
                format!("Function '{}' not found", name),
                self.current_line,
                self.current_col,
                None,
                self.current_len,
            ))
        }
    }

    pub(super) fn get_num(&mut self) -> Result<i64, ErrorHandler> {
        match self.next_token() {
            Some(Token::Literal(Literal::Int(num))) => Ok(num),
            Some(Token::OpType(OpType::Minus)) => match self.next_token() {
                Some(Token::Literal(Literal::Int(num))) => Ok(-num),
                _ => Err(ErrorHandler::new(
                    ErrorKind::Syntax,
                    "Expected number after '-'",
                    self.current_line,
                    self.current_col,
                    Some("integer".to_string()),
                    self.current_len,
                )),
            },
            _ => Err(ErrorHandler::new(
                ErrorKind::Syntax,
                "Expected number",
                self.current_line,
                self.current_col,
                Some("integer".to_string()),
                self.current_len,
            )),
        }
    }

    pub(super) fn get_name(&mut self) -> Result<&'a str, ErrorHandler> {
        match self.next_token() {
            Some(Token::Literal(Literal::Ident(name))) => Ok(name),
            _ => Err(ErrorHandler::new(
                ErrorKind::Syntax,
                "Expected variable name",
                self.current_line,
                self.current_col,
                Some("identifier".to_string()),
                self.current_len,
            )),
        }
    }

    pub(super) fn get_type(&mut self) -> Result<DataType, ErrorHandler> {
        match self.next_token() {
            Some(Token::VarType(tp)) => match tp {
                VarType::Int => Ok(DataType::Int),
                VarType::Float => Ok(DataType::Float),
                VarType::Bool => Ok(DataType::Bool),
                VarType::String => Ok(DataType::String),
            },
            _ => Err(ErrorHandler::new(
                ErrorKind::Syntax,
                "Expected type annotation",
                self.current_line,
                self.current_col,
                Some("type (int, float, bool, string)".to_string()),
                self.current_len,
            )),
        }
    }

    pub(super) fn get_var_type(&self, var_id: u16) -> DataType {
        self.variables[var_id as usize].data_type
    }

    pub(super) fn emit_u8_with_args(&mut self, opcode: u8, arg: u16) {
        self.bytecode.push(opcode);
        self.bytecode.push((arg & 0xFF) as u8);
        self.bytecode.push(((arg >> 8) & 0xFF) as u8);
    }

    pub(super) fn emit_u8(&mut self, opcode: u8) {
        self.bytecode.push(opcode);
    }
}
