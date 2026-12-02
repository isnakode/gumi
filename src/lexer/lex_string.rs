use crate::lexer::{Token, token::TokenKind};

impl super::Lexer<'_, '_> {
    pub(super) fn lex_string(&mut self) -> bool {
        let begin = self.index;

        self.bump();

        let found = self.seek_until(|&c| c == b'"');

        if !found {
            return false;
        }
        let end = self.index;

        self.bump();

        let str_content = &self.ctx.code[(begin + 1)..(end - 1)];

        let id = self.ctx.strings.get_or_save(str_content.to_string());
        self.tokens.push(Token {
            kind: TokenKind::String(id),
            begin,
            end,
        });

        true
    }
}
