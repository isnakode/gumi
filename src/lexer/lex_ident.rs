use crate::lexer::{Token, token::TokenKind};

impl super::Lexer<'_, '_> {
    pub(super) fn lex_ident(&mut self) {
        let begin = self.index;
        self.bump();
        self.seek_while(|c| c.is_ascii_alphanumeric() || *c == b'_');

        let end = self.index;

        let ident = &self.ctx.code[begin..end];

        let kind = match ident {
            "ruang" => TokenKind::Namespace,
            "kalo" => TokenKind::If,
            "ulang" => TokenKind::For,
            "pasti" => TokenKind::Const,
            "buat" => TokenKind::Var,
            "tapi" => TokenKind::Else,
            "bentuk" => TokenKind::Struct,
            "jenis" => TokenKind::Enum,
            "iya" => TokenKind::Bool(true),
            "tidak" => TokenKind::Bool(false),
            "jenis" => TokenKind::Enum,
            "kerjaan" => TokenKind::Func,
            v => {
                let id = self.ctx.idents.get_or_save(v.to_string());
                TokenKind::Ident(id)
            }
        };

        self.tokens.push(Token { kind, begin, end });
    }
}
