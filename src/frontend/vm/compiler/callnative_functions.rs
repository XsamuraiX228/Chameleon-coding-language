use super::bparser::Bparser;
use super::types::CallType;
use crate::{
    diagnostic::error_diangostic::{ErrorHandler, ErrorKind},
    frontend::{
        token::{FuncKeyWord, OpType, Token},
        vm::compiler::{opcodes::Opcode, types::DataType},
    },
};

impl<'a> Bparser<'a> {
    pub(super) fn parse_func(&mut self, fw_type: FuncKeyWord) -> Result<DataType, ErrorHandler> {
        if !matches!(self.peek_token(), Some(Token::OpType(OpType::LParen))) {
            let (line, col, len) = self.peek_span();
            return Err(ErrorHandler::new(
                ErrorKind::Syntax,
                "Expected '(' after function name",
                line,
                col,
                Some("(".to_string()),
                len,
            ));
        }

        self.next_token();

        let final_call_type = match fw_type {
            // Only Float
            FuncKeyWord::Sin => {
                let t = self.expr_bp(0)?;
                if t != DataType::Float {
                    return Err(ErrorHandler::new(
                        ErrorKind::Syntax,
                        "Sin expects Float",
                        self.current_line,
                        self.current_col,
                        Some("Float".to_string()),
                        self.current_len,
                    ));
                }
                CallType::Sin
            }
            FuncKeyWord::Cos => {
                let t = self.expr_bp(0)?;
                if t != DataType::Float {
                    return Err(ErrorHandler::new(
                        ErrorKind::Syntax,
                        "Cos expects Float",
                        self.current_line,
                        self.current_col,
                        Some("Float".to_string()),
                        self.current_len,
                    ));
                }
                CallType::Cos
            }
            FuncKeyWord::Sqrt => {
                let t = self.expr_bp(0)?;
                if t != DataType::Float {
                    return Err(ErrorHandler::new(
                        ErrorKind::Syntax,
                        "Sqrt expects Float",
                        self.current_line,
                        self.current_col,
                        Some("Float".to_string()),
                        self.current_len,
                    ));
                }
                CallType::Sqrt
            }

            // Int or Float
            FuncKeyWord::Abs => {
                let t = self.expr_bp(0)?;
                match t {
                    DataType::Int => CallType::AbsInt,
                    DataType::Float => CallType::AbsFloat,
                    _ => {
                        return Err(ErrorHandler::new(
                            ErrorKind::Syntax,
                            "Abs expects Int or Float",
                            self.current_line,
                            self.current_col,
                            Some("Int or Float".to_string()),
                            self.current_len,
                        ));
                    }
                }
            }

            // Binary functions
            FuncKeyWord::Max | FuncKeyWord::Min | FuncKeyWord::Random => {
                let val_1_type = self.expr_bp(0)?;

                if !matches!(self.peek_token(), Some(Token::Comma)) {
                    let (line, col, len) = self.peek_span();
                    return Err(ErrorHandler::new(
                        ErrorKind::Syntax,
                        "Expected ',' after first argument",
                        line,
                        col,
                        Some(",".to_string()),
                        len,
                    ));
                }

                self.next_token();

                let val_2_type = self.expr_bp(0)?;

                if val_1_type != val_2_type {
                    return Err(ErrorHandler::new(
                        ErrorKind::Syntax,
                        "Type mismatch in function",
                        self.current_line,
                        self.current_col,
                        Some(format!("{:?}", val_1_type)),
                        self.current_len,
                    ));
                }

                match fw_type {
                    FuncKeyWord::Max => {
                        if val_1_type == DataType::Int {
                            CallType::MaxInt
                        } else {
                            CallType::MaxFloat
                        }
                    }
                    FuncKeyWord::Min => {
                        if val_1_type == DataType::Int {
                            CallType::MinInt
                        } else {
                            CallType::MinFloat
                        }
                    }
                    FuncKeyWord::Random => {
                        if val_1_type == DataType::Int {
                            CallType::RandomInt
                        } else {
                            CallType::RandomFloat
                        }
                    }
                    _ => unreachable!(),
                }
            }
        };

        let return_type = match final_call_type {
            CallType::Sin
            | CallType::Cos
            | CallType::Sqrt
            | CallType::AbsFloat
            | CallType::MinFloat
            | CallType::MaxFloat
            | CallType::RandomFloat => DataType::Float,
            CallType::AbsInt | CallType::MinInt | CallType::MaxInt | CallType::RandomInt => {
                DataType::Int
            }
        };

        if !matches!(self.peek_token(), Some(Token::OpType(OpType::RParen))) {
            let (line, col, len) = self.peek_span();
            return Err(ErrorHandler::new(
                ErrorKind::Syntax,
                "Expected ')' to close function",
                line,
                col,
                Some(")".to_string()),
                len,
            ));
        }

        self.next_token();

        self.emit_u8(Opcode::CallNative as u8);
        self.emit_u8(final_call_type as u8);
        Ok(return_type)
    }
}
