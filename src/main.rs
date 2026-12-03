use crate::{
    context::Context,
    lexer::Lexer,
    parser::{Parser, SymbolKind},
};

mod context;
mod interner;
mod lexer;
mod parser;

fn main() {
    let code = include_str!("../test/testdata/awal.aru");
    let mut ctx = Context::new(code);

    let lexer = Lexer::new(&mut ctx);
    let tokens = lexer.tokenize();

    let mut parser = Parser::new(&mut ctx, &tokens);
    parser.collect();
    parser.parse();
}
