mod node;
mod parse_stmt;
mod parser_error;
mod utility;

use std::mem;

use crate::{
    context::Context,
    interner::IdentId,
    lexer::token::{Token, TokenKind},
    parser::node::Node,
};

#[derive(Clone, Copy, Debug)]
struct ScopeId(usize);

#[derive(Clone, Copy, Debug)]
struct SymbolId(usize);

#[derive(Debug)]
enum SymbolKind {
    VarName,
    ConstName,
    FuncName,
    Generic,
    Type,
    Alias,
}

#[derive(Debug)]
pub struct Symbol {
    id: IdentId,
    kind: SymbolKind,
}

#[derive(Debug)]
pub struct Scope {
    parent: Option<ScopeId>,
    symbols: Vec<SymbolId>,
}

pub struct Parser<'ctx, 'src> {
    ctx: &'ctx mut Context<'src>,

    symbols: Vec<Symbol>,
    scopes: Vec<Scope>,
    nodes: Vec<Node>,

    current_scope: ScopeId,
    index: usize,

    tokens: &'ctx [Token],
}

impl<'ctx, 'src> Parser<'ctx, 'src> {
    pub fn new(ctx: &'ctx mut Context<'src>, tokens: &'ctx [Token]) -> Self {
        let mut scopes = Vec::new();
        scopes.push(Scope {
            parent: None,
            symbols: Vec::new(),
        });

        let mut collector = Self {
            ctx,
            symbols: Vec::new(),
            nodes: Vec::new(),
            scopes,
            tokens,
            index: 0,
            current_scope: ScopeId(0),
        };

        collector.insert("a8", SymbolKind::Type);
        collector.insert("a16", SymbolKind::Type);
        collector.insert("a32", SymbolKind::Type);
        collector.insert("a64", SymbolKind::Type);
        collector.insert("c8", SymbolKind::Type);
        collector.insert("c16", SymbolKind::Type);
        collector.insert("c32", SymbolKind::Type);
        collector.insert("c64", SymbolKind::Type);
        collector.insert("kosong", SymbolKind::Type);

        collector
    }
    pub fn collect(&mut self) -> (Vec<Scope>, Vec<Symbol>) {
        use TokenKind::*;

        while let Some(token) = self.peak() {
            match token.kind {
                Const | Var => {
                    self.parse_stmt();
                }
                If => todo!(),
                For => todo!(),
                Else => todo!(),
                Enum => todo!(),
                Struct => todo!(),
                Func => {
                    self.bump();
                    let Some(Token {
                        kind: Ident(ident_id),
                        ..
                    }) = self.peak()
                    else {
                        todo!()
                    };
                    self.insert_by_id(*ident_id, SymbolKind::FuncName);

                    self.expect(LParent).unwrap();
                    self.bump();

                    let mut param_ids = Vec::new();
                    if !matches!(self.peak(), Some(Token { kind: RParent, .. })) {
                        self.push_scope();
                        loop {
                            let Some(Token {
                                kind: Ident(param_ident_id),
                                ..
                            }) = self.peak()
                            else {
                                todo!()
                            };
                            self.bump();

                            self.expect(Colon).unwrap();
                            self.bump();

                            let Some(Token {
                                kind: Ident(type_ident_id),
                                ..
                            }) = self.peak()
                            else {
                                todo!()
                            };
                            self.bump();

                            let name_id = self.add_node(Node::Ident {
                                ident_id: *param_ident_id,
                            });
                            let type_id = self.add_node(Node::Ident {
                                ident_id: *type_ident_id,
                            });

                            let param_id = self.add_node(Node::Param {
                                name: name_id,
                                typename: type_id,
                            });

                            param_ids.push(param_id);

                            if let Some(Token { kind: RParent, .. }) = self.peak() {
                                break;
                            }
                        }
                    }
                    self.bump();

                    self.expect(LBrace).unwrap();
                    self.bump();
                }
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
                Ident(_) => todo!(),
                Str(_) => todo!(),
                Colon => todo!(),
                SemiColon => todo!(),
                Alias => todo!(),
            }
        }

        (mem::take(&mut self.scopes), mem::take(&mut self.symbols))
    }
}
