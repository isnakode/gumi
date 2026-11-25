use crate::lexer::{Token, token::TokenKind};

impl super::Lexer<'_, '_> {
    pub(super) fn lex_char(&mut self) -> bool {
        let begin = self.index;

        self.bump();

        let found = self.seek_until(|&c| c == b'\'');

        if !found {
            return false;
        }

        let end = self.index;

        self.bump();

        self.tokens.push(Token {
            kind: TokenKind::Char,
            begin,
            end,
        });

        true
    }
}
