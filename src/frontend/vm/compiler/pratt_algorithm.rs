use crate::diagnostic::error_diangostic::{ErrorHandler, ErrorKind};
use crate::frontend::token::{KeyWordType, Literal, OpType, Token};

use super::bparser::Bparser;
use super::opcodes::Opcode;
use super::types::{Constants, DataType};

impl<'a> Bparser<'a> {
    pub(super) fn handle_assignment_op(
        &mut self,
        var_name: &'a str,
        int_op: Opcode,
        float_op: Opcode,
        is_inc_or_dec: bool,
    ) -> Result<(), ErrorHandler> {
        // Get the variable index to get the type, call LoadVar and StoreVar
        let var_idx = self.find_variable(var_name)?;
        self.to_u8_with_args(Opcode::LoadVar as u8, var_idx);
        let var_type = self.get_var_type(var_idx);

        // True than we have tokens ++ or --
        if is_inc_or_dec {
            match var_type {
                DataType::Int => {
                    let const_idx = self.add_constant(Constants::Int(1));
                    self.to_u8_with_args(Opcode::LoadConst as u8, const_idx);
                }
                DataType::Float => {
                    let const_idx = self.add_constant(Constants::Float(1.0));
                    self.to_u8_with_args(Opcode::LoadConst as u8, const_idx);
                }
                _ => {
                    return Err(ErrorHandler::new(
                        ErrorKind::Syntax,
                        "Modification can only be applied to Int or Float",
                        self.current_line,
                        self.current_col,
                        None,
                        self.current_len,
                    ));
                }
            }
        // False than we have tokens += or  -=
        } else {
            let right_type = self.expr_bp(0)?;
            if var_type != right_type {
                return Err(ErrorHandler::new(
                    ErrorKind::Syntax,
                    format!(
                        "Type mismatch: cannot apply operation to {:?} and {:?}",
                        var_type, right_type
                    ),
                    self.current_line,
                    self.current_col,
                    None,
                    self.current_len,
                ));
            }
        }

        // We use our int_op and float_op to send the correct opcode
        match var_type {
            DataType::Int => self.to_u8(int_op as u8),
            DataType::Float => self.to_u8(float_op as u8),
            _ => {
                return Err(ErrorHandler::new(
                    ErrorKind::Syntax,
                    "Operation can only be applied to Int or Float",
                    self.current_line,
                    self.current_col,
                    None,
                    self.current_len,
                ));
            }
        }

        // Call StoreVar to rewrite the new value
        self.to_u8_with_args(Opcode::StoreVar as u8, var_idx);

        Ok(())
    }

    pub fn expr_bp(&mut self, min_bp: u16) -> Result<DataType, ErrorHandler> {
        let mut current_type = match self.next_token() {
            Some(Token::Literal(Literal::Int(num))) => {
                let int_idx = self.add_constant(Constants::Int(num));
                self.to_u8_with_args(Opcode::LoadConst as u8, int_idx);
                DataType::Int
            }
            Some(Token::Literal(Literal::Float(num))) => {
                let float_idx = self.add_constant(Constants::Float(num));
                self.to_u8_with_args(Opcode::LoadConst as u8, float_idx);
                DataType::Float
            }
            Some(Token::Literal(Literal::Bool(b))) => {
                let bool_idx = self.add_constant(Constants::Bool(b));
                self.to_u8_with_args(Opcode::LoadConst as u8, bool_idx);
                DataType::Bool
            }
            Some(Token::Literal(Literal::Ident(name))) => {
                if let Some(Token::OpType(OpType::LParen)) = self.peek_token() {
                    let func_name = name;
                    self.next_token();

                    let mut arg_count = 0;
                    while !matches!(self.peek_token(), Some(Token::OpType(OpType::RParen))) {
                        self.expr_bp(0)?;
                        arg_count += 1;

                        if matches!(self.peek_token(), Some(Token::Comma)) {
                            self.next_token(); // Skip ,
                        }
                    }
                    self.next_token(); // Skip )

                    let func_id = self.find_function(func_name)?;
                    let func = self.function_list.get(func_id).unwrap();

                    if arg_count != func.args_amout {
                        return Err(ErrorHandler::new(
                            ErrorKind::Syntax,
                            format!("Expected {} args, got {}", func.args_amout, arg_count),
                            self.current_line,
                            self.current_col,
                            None,
                            self.current_len,
                        ));
                    }
                    let return_type = func.return_type;
                    self.to_u8_with_args(Opcode::Call as u8, func_id as u16);
                    return Ok(return_type);
                } else {
                    let var_idx = self.find_variable(name)?;
                    self.to_u8_with_args(Opcode::LoadVar as u8, var_idx);
                    let data_type = self.get_var_type(var_idx);
                    data_type
                }
            }
            Some(Token::Literal(Literal::Text(t))) => {
                let str_idx = self.add_constant(Constants::Text(t.to_string()));
                self.to_u8_with_args(Opcode::LoadConst as u8, str_idx);
                DataType::String
            }
            Some(Token::OpType(OpType::LParen)) => {
                let inner_type = self.expr_bp(0)?;
                if let Some(token) = self.next_token() {
                    if token != Token::OpType(OpType::RParen) {
                        return Err(ErrorHandler::new(
                            ErrorKind::Syntax,
                            "Expected matching ')'",
                            self.current_line,
                            self.current_col,
                            Some(")".to_string()),
                            self.current_len,
                        ));
                    }
                }
                inner_type
            }
            Some(Token::KeyWord(KeyWordType::Not)) => {
                self.expr_bp(0)?;
                self.to_u8(Opcode::Not as u8);
                DataType::Bool
            }
            Some(Token::OpType(op_type)) => match op_type {
                OpType::Plus | OpType::Minus => {
                    let num_type = self.expr_bp(11)?;
                    if num_type != DataType::Int && num_type != DataType::Float {
                        return Err(ErrorHandler::new(
                            ErrorKind::Syntax,
                            "Unary operator can only be applied to Int or Float",
                            self.current_line,
                            self.current_col,
                            None,
                            self.current_len,
                        ));
                    }
                    if op_type == OpType::Minus {
                        match num_type {
                            DataType::Int => self.to_u8(Opcode::INegate as u8),
                            DataType::Float => self.to_u8(Opcode::FNegate as u8),
                            _ => {
                                return Err(ErrorHandler::new(
                                    ErrorKind::Syntax,
                                    "Unexpected tokens in Negate function",
                                    self.current_line,
                                    self.current_col,
                                    None,
                                    self.current_len,
                                ));
                            }
                        }
                    }
                    num_type
                }
                _ => {
                    return Err(ErrorHandler::new(
                        ErrorKind::Syntax,
                        "Unexpected operator",
                        self.current_line,
                        self.current_col,
                        None,
                        self.current_len,
                    ));
                }
            },
            Some(Token::FuncWord(fw)) => self.parse_func(fw)?,
            Some(Token::Unexpected(bad)) => {
                return Err(ErrorHandler::new(
                    ErrorKind::Syntax,
                    format!("Invalid token in expression: {}", bad),
                    self.current_line,
                    self.current_col,
                    None,
                    self.current_len,
                ));
            }
            _ => {
                return Err(ErrorHandler::new(
                    ErrorKind::Syntax,
                    "Expected number or variable",
                    self.current_line,
                    self.current_col,
                    None,
                    self.current_len,
                ));
            }
        };

        while let Some(next_t) = self.peek_token() {
            let (l_bp, r_bp) = match next_t {
                Token::KeyWord(KeyWordType::Or) => (1, 2),
                Token::KeyWord(KeyWordType::And) => (3, 4),
                Token::CmpOp(_) => (5, 6),
                Token::OpType(op_type) => match op_type {
                    OpType::Plus | OpType::Minus => (7, 8),
                    OpType::Multiply | OpType::Divide | OpType::Mod => (9, 10),
                    OpType::Power => (13, 12),
                    _ => break,
                },
                _ => break,
            };

            if l_bp < min_bp {
                break;
            }

            let op_token = self.next_token().unwrap();

            let right_type = self.expr_bp(r_bp)?;

            let result_type = match op_token {
                Token::KeyWord(KeyWordType::And) | Token::KeyWord(KeyWordType::Or) => {
                    if current_type != DataType::Bool || right_type != DataType::Bool {
                        return Err(ErrorHandler::new(
                            ErrorKind::Syntax,
                            "Logical operators expect Boolean expressions",
                            self.current_line,
                            self.current_col,
                            None,
                            self.current_len,
                        ));
                    }
                    DataType::Bool
                }
                Token::CmpOp(_) => {
                    if current_type != right_type {
                        return Err(ErrorHandler::new(
                            ErrorKind::Syntax,
                            "Cannot compare different types",
                            self.current_line,
                            self.current_col,
                            None,
                            self.current_len,
                        ));
                    }
                    DataType::Bool
                }
                Token::OpType(_) => {
                    if current_type != right_type {
                        println!("{:?}", current_type);
                        println!("{:?}", right_type);
                        return Err(ErrorHandler::new(
                            ErrorKind::Syntax,
                            "Type mismatch in math expression",
                            self.current_line,
                            self.current_col,
                            None,
                            self.current_len,
                        ));
                    }
                    current_type
                }
                _ => unreachable!(),
            };

            match op_token {
                Token::KeyWord(KeyWordType::And) => self.to_u8(Opcode::And as u8),
                Token::KeyWord(KeyWordType::Or) => self.to_u8(Opcode::Or as u8),
                Token::CmpOp(token) => match current_type {
                    DataType::Int => self.to_u8(token.to_opcode_int() as u8),
                    DataType::Float => self.to_u8(token.to_opcode_float() as u8),
                    _ => {
                        return Err(ErrorHandler::new(
                            ErrorKind::Syntax,
                            "Invalid operation for this data type",
                            self.current_line,
                            self.current_col,
                            None,
                            self.current_len,
                        ));
                    }
                },
                Token::OpType(op_type) => match current_type {
                    DataType::Int => self.to_u8(op_type.to_opcode_int() as u8),
                    DataType::Float => self.to_u8(op_type.to_opcode_float() as u8),
                    _ => {
                        return Err(ErrorHandler::new(
                            ErrorKind::Syntax,
                            "Invalid operation for this data type",
                            self.current_line,
                            self.current_col,
                            None,
                            self.current_len,
                        ));
                    }
                },
                _ => unreachable!(),
            }
            current_type = result_type
        }
        Ok(current_type)
    }
}
