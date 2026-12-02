use crate::lexer::token::{Token, TokenKind};

impl super::Lexer<'_, '_> {
    pub(super) fn lex_operator(&mut self) {
        let begin = self.index;
        let kind = match self.consume() {
            b'=' => {
                if let Some(b'=') = self.peak() {
                    self.bump();
                    TokenKind::Eq
                } else {
                    TokenKind::Assign
                }
            }
            b'&' => {
                if let Some(b'&') = self.peak() {
                    self.bump();
                    TokenKind::And
                } else {
                    TokenKind::Ref
                }
            }
            b'+' => {
                if let Some(b'=') = self.peak() {
                    self.bump();
                    TokenKind::AddAssign
                } else {
                    TokenKind::Add
                }
            }
            b'-' => {
                if let Some(b'=') = self.peak() {
                    self.bump();
                    TokenKind::MinAssign
                } else {
                    TokenKind::Min
                }
            }
            b'*' => {
                if let Some(b'=') = self.peak() {
                    self.bump();
                    TokenKind::MulAssign
                } else {
                    TokenKind::Mul
                }
            }
            b'%' => {
                if let Some(b'=') = self.peak() {
                    self.bump();
                    TokenKind::ModAssign
                } else {
                    TokenKind::Mod
                }
            }
            b'/' => {
                if let Some(b'/') = self.peak() {
                    self.bump();
                    self.seek_until(|&c| c == b'\n' || c == b'\r');
                    return;
                } else if let Some(b'=') = self.peak() {
                    self.bump();
                    TokenKind::DivAssign
                } else {
                    TokenKind::Div
                }
            }
            b'>' => {
                if let Some(b'=') = self.peak() {
                    self.bump();
                    TokenKind::GtEq
                } else {
                    TokenKind::Gt
                }
            }
            b'<' => {
                if let Some(b'=') = self.peak() {
                    self.bump();
                    TokenKind::LtEq
                } else {
                    TokenKind::Lt
                }
            }
            b'!' => {
                if let Some(b'=') = self.peak() {
                    self.bump();
                    TokenKind::NotEq
                } else {
                    TokenKind::Not
                }
            }
            b'\r' => {
                if let Some(b'\n') = self.peak() {
                    self.bump();
                };
                return;
            }
            b'\n' => return,
            b'(' => TokenKind::LParent,
            b')' => TokenKind::RParent,
            b'{' => TokenKind::LBrace,
            b'}' => TokenKind::RBrace,
            b':' => TokenKind::Colon,
            b';' => TokenKind::SemiColon,
            b'.' => TokenKind::Dot,
            b',' => TokenKind::Comma,
            b'^' => TokenKind::Hat,
            t => todo!("{t:?} not implemented yet"),
        };

        self.tokens.push(Token {
            kind,
            begin,
            end: self.index,
        });
    }
}
