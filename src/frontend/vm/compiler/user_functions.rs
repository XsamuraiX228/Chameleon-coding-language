use crate::{
    diagnostic::error_diangostic::{ErrorHandler, ErrorKind},
    frontend::{
        token::{FuncOp, OpType, Token},
        vm::compiler::{bparser::Bparser, opcodes::Opcode, types::DataType},
    },
};

use super::types::VarInfo;

#[allow(dead_code)]

pub struct UserFunction<'a> {
    pub name: String,
    pub function_bc: Vec<u8>,
    pub local_vars: Vec<VarInfo<'a>>,
    pub args_amout: usize,
    pub return_type: DataType,
}

impl<'a> Bparser<'a> {
    pub(super) fn parse_user_fc(&mut self) -> Result<DataType, ErrorHandler> {
        self.next_token(); // Skip FN

        let f_name = self.get_name()?; // Get the name of our functions

        // Generate unique id for every new function and pre-register it
        let func_id = self.reserve_function(f_name)?;

        let global_bytecode = std::mem::take(&mut self.bytecode);
        let global_variables = std::mem::take(&mut self.variables);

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
        self.next_token(); // Skip (
        let mut agrs_count = 0;

        while !matches!(self.peek_token(), Some(Token::OpType(OpType::RParen))) {
            let var_name = self.get_name()?; // Get var name

            if !matches!(self.peek_token(), Some(Token::UserFunc(FuncOp::Colon))) {
                let (line, col, len) = self.peek_span();
                return Err(ErrorHandler::new(
                    ErrorKind::Syntax,
                    "Expected ':' after variable name",
                    line,
                    col,
                    Some(":".to_string()),
                    len,
                ));
            }
            self.next_token(); // Skip :

            let var_type = self.get_type()?;
            self.add_variable(var_name, var_type);
            agrs_count += 1;

            if matches!(self.peek_token(), Some(Token::Comma)) {
                self.next_token(); // Skip ,

                if matches!(self.peek_token(), Some(Token::OpType(OpType::RParen))) {
                    return Err(ErrorHandler::new(
                        ErrorKind::Syntax,
                        "Trailing comma is not allowed",
                        self.current_line,
                        self.current_col,
                        None,
                        self.current_len,
                    ));
                }
            }
        }
        self.next_token(); // Skip )

        if let Some(function) = self.function_list.get_mut(func_id) {
            function.args_amout = agrs_count
        }

        if !matches!(self.peek_token(), Some(Token::UserFunc(FuncOp::Arrow))) {
            let (line, col, len) = self.peek_span();
            return Err(ErrorHandler::new(
                ErrorKind::Syntax,
                "Expected '->' to specify return type",
                line,
                col,
                Some("->".to_string()),
                len,
            ));
        }
        self.next_token(); // Skip ->

        let return_type = self.get_type()?;

        if !matches!(self.peek_token(), Some(Token::UserFunc(FuncOp::OpenCurly))) {
            let (line, col, len) = self.peek_span();
            return Err(ErrorHandler::new(
                ErrorKind::Syntax,
                "Expected '{' before function body",
                line,
                col,
                Some("{".to_string()),
                len,
            ));
        }
        self.next_token(); // Skip {

        let old_return_type = self.return_type;
        let old_has_return = self.has_return;

        self.return_type = return_type;
        self.has_return = false;

        while !matches!(self.peek_token(), Some(Token::UserFunc(FuncOp::CloseCurly))) {
            if matches!(self.peek_token(), Some(Token::EOF) | None) {
                let (line, col, len) = self.peek_span();
                return Err(ErrorHandler::new(
                    ErrorKind::Syntax,
                    "Expected } after function body",
                    line,
                    col,
                    Some("{".to_string()),
                    len,
                ));
            }
            self.byteparse_block()?;
        }
        self.next_token(); // Skip }

        if !self.has_return {
            return Err(ErrorHandler::new(
                ErrorKind::Syntax,
                format!("Function '{}' is missing a return statement", f_name),
                self.current_line,
                self.current_col,
                None,
                self.current_len,
            ));
        }

        let function_bc = std::mem::take(&mut self.bytecode);
        let local_vars = std::mem::take(&mut self.variables);

        let current_func_return_type = self.return_type;
        self.return_type = old_return_type;
        self.has_return = old_has_return;

        let user_func = UserFunction {
            name: f_name.to_string(),
            function_bc,
            local_vars,
            args_amout: agrs_count,
            return_type: current_func_return_type,
        };

        self.update_function_body(func_id, user_func);

        self.bytecode = global_bytecode;
        self.variables = global_variables;

        Ok(return_type)
    }

    pub(super) fn parse_return(&mut self) -> Result<bool, ErrorHandler> {
        self.next_token(); // Skip RETURN

        let result_type = self.expr_bp(0)?;
        let expected = self.return_type;

        if result_type != expected {
            return Err(ErrorHandler::new(
                ErrorKind::Syntax,
                format!(
                    "Mismatched return type. Expected {:?}, found {:?}",
                    expected, result_type
                ),
                self.current_line,
                self.current_col,
                Some(format!("{:?}", expected)),
                self.current_len,
            ));
        }

        self.to_u8(Opcode::Return as u8);
        self.has_return = true;

        Ok(true)
    }
}
