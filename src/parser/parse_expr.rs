// use crate::{lexer::token::TokenKind, parser::parser_error::ParserError};

// impl super::Parser<'_, '_> {
//     pub(crate) fn parse_expr(&mut self) -> Result<usize, ParserError> {
//         use TokenKind::*;
//         let Some(start_kind) = self.peak_kind() else {
//             todo!()
//         };

//         match start_kind {
//            String(_) =>
//         }

//         if !start_kind.is_expr_starter() {
//             return Err(ParserError::Unexpected);
//         };

//         self.bump();
//         let Some(op_kind) = self.peak_kind() else {
//             todo!()
//         };

//         if !op_kind.is_operator() {
//             return Err(ParserError::Unexpected);
//         };
//     }
// }
