use crate::lexer::token::TokenKind;

impl super::Parser<'_, '_> {
    pub(crate) fn parse(&mut self) {
        use TokenKind::*;
        while let Some(token) = self.peak() {
            match &token.kind {
                Func => {
                    self.parse_func_decl();
                }
                t => todo!("{t:?} not implemented yet"),
            }
        }
    }
}
