use crate::{
    lexer::token::TokenKind,
    parser::{
        node::Node,
        parser_error::{ParserError, ParserResult},
        report::Report,
    },
};

impl super::Parser<'_, '_> {
    pub(super) fn parse_func_decl(&mut self) -> Option<()> {
        self.bump();

        if let TokenKind::Ident(ident_id) = self.peak_kind()? {
            self.bump();
            if TokenKind::LParent == self.peak_kind()? {
                self.bump();
                self.parse_param();
            }
        }

        Some(())
    }
}
