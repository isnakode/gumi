use crate::{
    lexer::token::{Token, TokenKind},
    parser::SymbolKind,
};

impl super::Parser<'_, '_> {
    pub(super) fn parse_stmt(&mut self) {
        use TokenKind::*;

        let token = self.consume().unwrap();
        match token.kind {
            Const => {
                self.bump();
                let Some(Token {
                    kind: Ident(ident_id),
                    ..
                }) = self.peak()
                else {
                    todo!()
                };

                self.insert_by_id(*ident_id, SymbolKind::Const);
                self.seek_until(|c| *c == SemiColon);
                self.bump();
            }
            Var => {
                self.bump();
                let Some(Token {
                    kind: Ident(ident_id),
                    ..
                }) = self.peak()
                else {
                    todo!()
                };

                self.insert_by_id(*ident_id, SymbolKind::Var);
                self.seek_until(|c| *c == SemiColon);
                self.bump();
            }
            If => todo!(),
            For => todo!(),
            Else => todo!(),
            Enum => todo!(),
            Struct => todo!(),
            Func => todo!(),
            Alias => todo!(),
            Assign => todo!(),
            AddAssign => todo!(),
            MinAssign => todo!(),
            MulAssign => todo!(),
            DivAssign => todo!(),
            ModAssign => todo!(),
            LParent => todo!(),
            RParent => todo!(),
            LBrace => todo!(),
            RBrace => todo!(),
            LSquare => todo!(),
            RSquare => todo!(),
            LAngle => todo!(),
            RAngle => todo!(),
            Colon => todo!(),
            SemiColon => todo!(),
            Add => todo!(),
            Min => todo!(),
            Mul => todo!(),
            Div => todo!(),
            Mod => todo!(),
            Eq => todo!(),
            Not => todo!(),
            Gt => todo!(),
            Lt => todo!(),
            GtEq => todo!(),
            LtEq => todo!(),
            NotEq => todo!(),
            Number => todo!(),
            Char => todo!(),
            Ident(ident_id) => {
                self.seek_until(|c| *c == SemiColon);
                self.bump();
            }
            String(string_id) => todo!(),
            Dot => todo!(),
            Comma => todo!(),
            Hat => todo!(),
            And => todo!(),
            Ref => todo!(),
            Namespace => todo!(),
            Bool(_) => todo!(),
        }
    }
}
