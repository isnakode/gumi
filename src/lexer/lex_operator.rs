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
            // b'\r' => {
            //     if let Some(b'\n') = self.peak() {
            //         self.bump();
            //         TokenKind::NewLine
            //     } else {
            //         TokenKind::NewLine
            //     }
            // }
            // b'\n' => TokenKind::NewLine,
            b'(' => TokenKind::LParent,
            b')' => TokenKind::RParent,
            b'{' => TokenKind::LBrace,
            b'}' => TokenKind::RBrace,
            _ => todo!(),
        };

        self.tokens.push(Token {
            kind,
            begin,
            end: self.index,
        });
        self.bump();
    }
}
