use crate::{lexer::token::TokenKind, parser::node::Node};

impl super::Parser<'_, '_> {
    pub(super) fn parse_type(&mut self) -> Option<usize> {

        if let TokenKind::Ident(ident_id) = self.peak_kind()? {
            self.bump();
        }

        Some(0)
    }
}
