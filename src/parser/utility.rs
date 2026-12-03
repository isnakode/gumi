use std::num::NonZeroUsize;

use crate::{
    interner::IdentId,
    lexer::token::{Token, TokenKind},
    parser::{
        Scope, ScopeId, Symbol, SymbolId, SymbolKind, node::Node, parser_error::ParserError,
        report::Report,
    },
};

impl<'ctx> super::Parser<'ctx, '_> {
    #[track_caller]
    pub(super) fn peak(&self) -> Option<&'ctx Token> {
        self.tokens.get(self.index)
    }

    pub(super) fn peak_kind(&self) -> Option<TokenKind> {
        self.tokens.get(self.index).map(|t| t.kind)
    }

    pub(super) fn consume(&self) -> Option<&Token> {
        self.tokens.get(self.index)
    }

    pub(super) fn expect(&mut self, kind: TokenKind) -> Result<&Token, ParserError> {
        let Some(token) = self.tokens.get(self.index) else {
            return Err(ParserError::EOF);
        };

        if token.kind != kind {
            todo!()
        };

        Ok(token)
    }

    pub(super) fn bump(&mut self) {
        self.index += 1;
    }

    pub(super) fn seek_while<F: Fn(&TokenKind) -> bool>(&mut self, matcher: F) {
        while let Some(c) = self.peak() {
            if !matcher(&c.kind) {
                break;
            }
            self.bump();
        }
    }

    pub(super) fn seek_until<F: Fn(&'ctx TokenKind) -> bool>(
        &mut self,
        matcher: F,
    ) -> Option<&'ctx Token> {
        while let Some(c) = self.peak() {
            if matcher(&c.kind) {
                return Some(c);
            }
            self.bump();
        }
        None
    }

    pub(super) fn push_scope(&mut self) {
        let id = self.scopes.len();
        self.scopes.push(Scope {
            parent: Some(self.current_scope),
            symbols: Vec::new(),
        });
        self.current_scope = ScopeId(id)
    }

    pub(super) fn pop_scope(&mut self) {
        let scope = &self.scopes[self.current_scope.0];

        let Some(parent) = scope.parent else {
            return;
        };

        self.current_scope = parent;
    }

    pub(super) fn insert(&mut self, ident: &str, kind: SymbolKind) {
        let ident_id = self.ctx.idents.get_or_save(ident.to_string());
        let scope = &mut self.scopes[self.current_scope.0];

        let id = SymbolId(self.symbols.len());
        self.symbols.push(Symbol { id: ident_id, kind });

        scope.symbols.push(id);
    }

    #[track_caller]
    pub(super) fn insert_by_id(&mut self, ident_id: IdentId, kind: SymbolKind) {
        let scope = &mut self.scopes[self.current_scope.0];

        let id = SymbolId(self.symbols.len());
        self.symbols.push(Symbol { id: ident_id, kind });

        scope.symbols.push(id);
    }

    pub(super) fn add_node(&mut self, node: Node) -> usize {
        let id = self.nodes.len();
        self.nodes.push(node);
        id
    }

    pub(super) fn report(&mut self, report: Report) {
        self.reports.push(report);
    }
}
