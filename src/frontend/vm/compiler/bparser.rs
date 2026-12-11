use std::collections::HashMap;
use std::iter::Peekable;
use std::vec::IntoIter;

use crate::diagnostic::error_diangostic::{ErrorHandler, ErrorKind};
use crate::dialect::SyntaxDict;
use crate::frontend::lexer::SpannedToken;
use crate::frontend::token::{KeyWordType, Literal, OpType, Token};
use crate::frontend::vm::compiler::opcodes::Opcode::{FAdd, FSub, IAdd, ISub};
use crate::frontend::vm::compiler::types::DataType;
use crate::frontend::vm::compiler::user_functions::UserFunction;

use super::opcodes::Opcode;
use super::types::{Constants, VarInfo};

pub struct Bparser<'a> {
    pub(super) lexer: Peekable<IntoIter<SpannedToken<'a>>>,
    pub(super) bytecode: Vec<u8>,
    pub(super) constants: Vec<Constants>,
    pub(super) variables: Vec<VarInfo<'a>>,
    pub(super) current_line: usize,
    pub(super) current_col: usize,
    pub(super) current_len: usize,
    pub(super) dialect: &'a SyntaxDict,
    pub(crate) function_list: Vec<UserFunction<'a>>,
    pub(super) function_regestry: HashMap<String, usize>,
    pub return_type: DataType,
    pub has_return: bool,
}

impl<'a> Bparser<'a> {
    pub fn new(tokens: Vec<SpannedToken<'a>>, dialect: &'a SyntaxDict) -> Self {
        Self {
            lexer: tokens.into_iter().peekable(),
            bytecode: Vec::new(),
            constants: Vec::new(),
            variables: Vec::new(),
            function_list: Vec::new(),
            function_regestry: HashMap::new(),
            current_line: 1,
            current_col: 1,
            current_len: 1,
            dialect,
            return_type: DataType::Int,
            has_return: false,
        }
    }

    pub(super) fn hard_expect(
        &mut self,
        expected: KeyWordType,
        context: KeyWordType,
    ) -> Result<(), ErrorHandler> {
        if matches!(self.peek_token(), Some(Token::KeyWord(kw)) if *kw == expected) {
            self.next_token();
            return Ok(());
        }

        let (line, col, len) = self.peek_span();
        let error_kw_str = self.dialect.get_kw_word(expected);
        let context_kw_str = self.dialect.get_kw_word(context);

        Err(ErrorHandler::new(
            ErrorKind::Syntax,
            format!("Missing keyword after '{}' block", context_kw_str),
            line,
            col,
            Some(error_kw_str),
            len,
        ))
    }

    pub fn debug_dump(&self) {
        println!("\n=== PARSER DEBUG INFO ===");

        // --- Константы ---
        println!("\n--- Constants Pool ({} items) ---", self.constants.len());
        for (i, c) in self.constants.iter().enumerate() {
            println!("  [{}] = {:?}", i, c);
        }

        // --- Глобальные переменные ---
        println!(
            "\n--- Global Variables ({} items) ---",
            self.variables.len()
        );
        for (i, v) in self.variables.iter().enumerate() {
            println!("  [{}] = {}", i, v.name);
        }

        // --- Глобальный байт-код ---
        println!(
            "\n--- Raw Main Bytecode ({} bytes) ---",
            self.bytecode.len()
        );
        for (i, &b) in self.bytecode.iter().enumerate() {
            print!("{:02X} ", b);
            if (i + 1) % 16 == 0 {
                println!();
            }
        }
        println!();

        // --- Функции пользователя ---
        println!("\n=== USER FUNCTIONS ===");
        if self.function_list.is_empty() {
            println!("  (None)");
        }

        for func in self.function_list.iter() {
            println!("\n> Function: {}", func.name);
            println!("  Local vars ({}):", func.local_vars.len());
            for (idx, v) in func.local_vars.iter().enumerate() {
                println!("    [{}] {:?}", idx, v);
            }

            println!("  Bytecode ({} bytes):", func.function_bc.len());
            print!("    ");
            for (idx, b) in func.function_bc.iter().enumerate() {
                print!("{:02X} ", b);
                if (idx + 1) % 16 == 0 && idx + 1 < func.function_bc.len() {
                    print!("\n    ");
                }
            }
            println!();
        }

        println!("\n=======================\n");
    }

    pub(super) fn reserve_function(&mut self, name: &str) -> Result<usize, ErrorHandler> {
        if self.function_regestry.contains_key(name) {
            let (line, col, len) = self.peek_span();
            return Err(ErrorHandler::new(
                ErrorKind::Syntax,
                format!("Redefinition of function '{}'", name),
                line,
                col,
                None,
                len,
            ));
        }

        let func_id = self.function_list.len();
        self.function_regestry.insert(name.to_string(), func_id);

        self.function_list.push(UserFunction {
            name: name.to_string(),
            function_bc: Vec::new(),
            local_vars: Vec::new(),
            args_amout: 0,
            return_type: DataType::Int,
        });

        Ok(func_id)
    }

    pub(super) fn update_function_body(&mut self, func_id: usize, function: UserFunction<'a>) {
        self.function_list[func_id] = function;
    }

    fn serialized(&self) -> Vec<u8> {
        let mut output: Vec<u8> = Vec::new();
        // Amount of number constants
        output.push((self.constants.len() & 0xFF) as u8);
        output.push((self.constants.len() >> 8) as u8);

        // We push every type of constant to our Vec<u8>
        // To separate them, we first push the unique code for every type
        for constant in &self.constants {
            match constant {
                Constants::Int(num) => {
                    output.push(0x01);
                    output.extend_from_slice(&num.to_le_bytes());
                }
                Constants::Float(num) => {
                    output.push(0x02);
                    output.extend_from_slice(&num.to_le_bytes());
                }
                Constants::Bool(b) => {
                    output.push(0x03);
                    output.push(if *b { 1 } else { 0 });
                }
                Constants::Text(text) => {
                    output.push(0x04);
                    let text_bytes = text.as_bytes();
                    let text_len = text_bytes.len() as u16;

                    output.extend_from_slice(&text_len.to_le_bytes());
                    output.extend_from_slice(text_bytes);
                }
            }
        }

        output.push((self.variables.len() & 0xFF) as u8);
        output.push((self.variables.len() >> 8) as u8);

        output.extend_from_slice(&self.bytecode);
        output
    }

    pub fn start_byteparsing(&mut self) -> Result<Vec<u8>, Vec<ErrorHandler>> {
        let mut errors: Vec<ErrorHandler> = Vec::new();
        let before = self.current_col;
        while self.peek_token().is_some() {
            if let Err(err) = self.byteparse_block() {
                errors.push(err);
                self.synchronize();
                if self.current_col == before {
                    self.next_token();
                }
            }
        }

        if !errors.is_empty() {
            return Err(errors);
        }

        self.emit_u8(Opcode::Stop as u8);
        Ok(self.serialized())
    }

    fn synchronize(&mut self) {
        while let Some(token) = self.peek_token() {
            match token {
                Token::Newline | Token::Semicolon => {
                    self.next_token();
                    break;
                }
                Token::KeyWord(
                    KeyWordType::Let
                    | KeyWordType::Print
                    | KeyWordType::If
                    | KeyWordType::While
                    | KeyWordType::Func
                    | KeyWordType::Return,
                ) => break,
                _ => {
                    self.next_token();
                }
            }
        }
    }

    pub fn byteparse_block(&mut self) -> Result<(), ErrorHandler> {
        match self.peek_token() {
            Some(Token::KeyWord(KeyWordType::Print)) => self.parse_print(),
            Some(Token::KeyWord(KeyWordType::Println)) => self.parse_println(),
            Some(Token::KeyWord(KeyWordType::Let)) => self.parse_let(),
            Some(Token::KeyWord(KeyWordType::Input)) => self.parse_input(),
            Some(Token::KeyWord(KeyWordType::If)) => self.parse_if(),
            Some(Token::KeyWord(KeyWordType::While)) => self.parse_while(),
            Some(Token::KeyWord(KeyWordType::For)) => self.parse_for(),
            Some(Token::KeyWord(KeyWordType::Func)) => {
                self.parse_user_fc()?;
                Ok(())
            }
            Some(Token::KeyWord(KeyWordType::Return)) => {
                self.parse_return()?;
                Ok(())
            }
            Some(Token::Newline) => {
                self.next_token();
                Ok(())
            }
            Some(Token::EOF) => {
                self.next_token();
                Ok(())
            }
            Some(Token::Literal(Literal::Ident(name))) => {
                let var_name = *name;
                self.next_token();
                let op = match self.peek_token() {
                    Some(Token::OpType(OpType::Increment)) => Some((IAdd, FAdd, true)),
                    Some(Token::OpType(OpType::Decrement)) => Some((ISub, FSub, true)),
                    Some(Token::OpType(OpType::IncEqual)) => Some((IAdd, FAdd, false)),
                    Some(Token::OpType(OpType::DecEqual)) => Some((ISub, FSub, false)),
                    _ => None,
                };

                match op {
                    Some((int_op, float_op, postfix)) => {
                        self.next_token();
                        self.handle_assignment_op(var_name, int_op, float_op, postfix)?
                    }
                    None => {
                        let (line, col, len) = self.peek_span();
                        return Err(ErrorHandler::new(
                            ErrorKind::Syntax,
                            "Expected assignment or modification operator",
                            line,
                            col,
                            Some("++, --, +=, or -=".to_string()),
                            len,
                        ));
                    }
                };
                Ok(())
            }
            None => Ok(()),
            Some(t) => {
                let token_clone = t.clone();
                let (line, col, len) = self.peek_span();
                Err(ErrorHandler::new(
                    ErrorKind::Syntax,
                    format!("Unexpected token: {:?}", token_clone),
                    line,
                    col,
                    None,
                    len,
                ))
            }
        }
    }
}
