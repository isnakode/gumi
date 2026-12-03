mod collect_stmt;
mod collect_symbol;
mod data_type;
mod node;
mod parse_expr;
mod parse_func;
mod parser;
mod parser_error;
mod report;
mod utility;
mod parse_param;
mod parse_type;

use std::mem;

use crate::{
    context::Context,
    interner::IdentId,
    lexer::{
        Lexer,
        token::{Token, TokenKind},
    },
    parser::{node::Node, report::Report},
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
    Builtin,
    Struct,
    Alias,
    Enum,
    Param,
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

    nodes: Vec<Node>,
    reports: Vec<Report>,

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
            reports: Vec::new(),
            scopes,
            tokens,
            index: 0,
            current_scope: ScopeId(0),
        };

        collector.insert("a8", SymbolKind::Builtin);
        collector.insert("a16", SymbolKind::Builtin);
        collector.insert("a32", SymbolKind::Builtin);
        collector.insert("a64", SymbolKind::Builtin);
        collector.insert("c8", SymbolKind::Builtin);
        collector.insert("c16", SymbolKind::Builtin);
        collector.insert("c32", SymbolKind::Builtin);
        collector.insert("c64", SymbolKind::Builtin);
        collector.insert("kosong", SymbolKind::Builtin);
        collector.insert("teksm", SymbolKind::Builtin);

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
    parser.collect();

    // println!("\n--- Symbol ---\n");
    // for (i, scope) in scopes.iter().enumerate() {
    //     if scope.symbols.is_empty() {
    //         continue;
    //     }
    //     println!("scope id={} parent={:?}", i, scope.parent);

    //     for sym_id in &scope.symbols {
    //         let sym = &symbols[sym_id.0];
    //         if sym.kind != SymbolKind::Builtin {
    //             println!("{}{:?} => {}", "  ", sym, ctx.idents.resolve(sym.id))
    //         }
    //     }
    // }
}
