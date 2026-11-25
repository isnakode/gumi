use crate::lexer::{Token, token::TokenKind};

impl super::Lexer<'_, '_> {
    pub(super) fn lex_number(&mut self) {
        let begin = self.index;

        self.seek_while(|c| c.is_ascii_digit() || *c == b'_');

        let end = self.index;

        self.tokens.push(Token {
            kind: TokenKind::Number,
            begin,
            end,
        });
    }
}
