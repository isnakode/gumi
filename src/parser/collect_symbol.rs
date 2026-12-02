use std::mem;

use crate::{
    lexer::token::TokenKind,
    parser::{Scope, Symbol, SymbolKind, node::Node},
};

impl super::Parser<'_, '_> {
    pub fn collect_until(&mut self, until: Option<TokenKind>) -> (Vec<Scope>, Vec<Symbol>) {
        use TokenKind::*;

        while let Some(token) = self.peak() {
            if let Some(break_token) = &until {
                if *break_token == token.kind {
                    self.bump();
                    break;
                }
            }
            match &token.kind {
                Const | Var => {
                    self.parse_stmt();
                }
                Enum => {
                    self.bump();

                    let Some(Ident(enum_ident_id)) = self.peak_kind() else {
                        self.seek_until(|t| *t == RBrace);
                        break;
                    };

                    self.insert_by_id(*enum_ident_id, SymbolKind::Enum);
                    self.bump();

                    self.expect(LBrace).unwrap();
                    self.bump();

                    if !matches!(self.peak_kind(), Some(RBrace)) {
                        loop {
                            let Some(Ident(field_ident_id)) = self.peak_kind() else {
                                self.seek_until(|t| *t == RBrace);
                                break;
                            };
                            self.bump();
                            self.insert_by_id(*field_ident_id, SymbolKind::EnumField);

                            let Some(kind) = self.peak_kind() else {
                                todo!()
                            };

                            if *kind == Dot {
                                self.bump();
                                continue;
                            } else if *kind == RBrace {
                                break;
                            }
                        }
                    }
                    self.bump();
                }
                Func => {
                    self.bump();
                    let Some(Ident(ident_id)) = self.peak_kind() else {
                        todo!()
                    };
                    self.insert_by_id(*ident_id, SymbolKind::Func);
                    self.bump();

                    self.expect(LParent).unwrap();
                    self.bump();

                    self.push_scope();
                    if !matches!(self.peak_kind(), Some(RParent)) {
                        loop {
                            let Some(Ident(param_ident_id)) = self.peak_kind() else {
                                todo!()
                            };
                            self.insert_by_id(*param_ident_id, SymbolKind::Param);
                            self.bump();

                            self.expect(Colon).unwrap();
                            self.bump();

                            let Some(Ident(type_ident_id)) = self.peak_kind() else {
                                todo!()
                            };

                            self.bump();
                            if let Some(Hat) = self.peak_kind() {
                                self.bump();
                            }

                            match self.peak_kind() {
                                Some(kind) => match kind {
                                    Comma => self.bump(),
                                    RParent => break,
                                    _ => continue,
                                },
                                None => todo!(),
                            }
                        }
                    }
                    self.bump();

                    self.expect(LBrace).unwrap();
                    self.bump();

                    let Some(token) = self.peak() else { todo!() };
                    if !matches!(token.kind, RBrace) {
                        loop {
                            self.parse_stmt();

                            if matches!(self.peak_kind(), Some(RBrace)) {
                                break;
                            }
                        }
                    }
                    self.pop_scope();
                    self.bump();
                }
                Ident(_) => {
                    self.seek_until(|t| *t == SemiColon);
                    self.bump();
                }
                Namespace => {
                    self.bump();
                    let Some(Ident(ident_id)) = self.peak_kind() else {
                        todo!()
                    };
                    self.insert_by_id(*ident_id, SymbolKind::Namespace);
                    self.bump();

                    self.expect(LBrace).unwrap();
                    self.bump();

                    let token_kind = self.peak_kind().unwrap();
                    if !matches!(token_kind, RBrace) {
                        self.collect_until(Some(RBrace));
                    }
                    self.bump();
                }
                t => todo!("{:?} not implemented yet", t),
            }
        }

        (mem::take(&mut self.scopes), mem::take(&mut self.symbols))
    }
}
