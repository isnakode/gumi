mod collect_symbol;
mod data_type;
mod node;
mod parse_expr;
mod parse_stmt;
mod parser_error;
mod utility;

use std::mem;

use crate::{
    context::Context,
    interner::IdentId,
    lexer::{
        Lexer,
        token::{Token, TokenKind},
    },
    parser::node::Node,
};

#[derive(Clone, Copy, Debug)]
struct ScopeId(usize);

#[derive(Clone, Copy, Debug)]
struct SymbolId(usize);

#[derive(Debug, PartialEq, Eq)]
pub enum SymbolKind {
    Var,
    Const,
    Func,
    Generic,
    Type,
    Struct,
    Alias,
    Enum,
    Param,
    Namespace,
    EnumField,
}

#[derive(Debug)]
pub struct Symbol {
    pub id: IdentId,
    pub kind: SymbolKind,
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
        collector.insert("teksm", SymbolKind::Type);

        collector
    }
}

#[test]
fn test_symbol() {
    let code = &include_str!("../test/testdata/awal.aru");

    let mut ctx = Context::new(code);
    let lexer = Lexer::new(&mut ctx);
    let tokens = lexer.tokenize();

    let mut parser = Parser::new(&mut ctx, &tokens);
    let (scopes, symbols) = parser.collect_until(None);

    println!("\n--- Symbol ---\n");
    for (i, scope) in scopes.iter().enumerate() {
        if scope.symbols.is_empty() {
            continue;
        }
        println!("scope id={} parent={:?}", i, scope.parent);

        for sym_id in &scope.symbols {
            let sym = &symbols[sym_id.0];
            if sym.kind != SymbolKind::Type {
                println!("{}{:?} => {}", "  ", sym, ctx.idents.resolve(sym.id))
            }
        }
    }
}
