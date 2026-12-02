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
    // for token in &tokens {
    //     println!("{}", token)
    // }

    let mut collector = Parser::new(&mut ctx, &tokens);
    let (scopes, symbols) = collector.collect_until(None);

    println!("\n--- Symbol ---\n");
    for sym in &symbols {
        if sym.kind != SymbolKind::Type {
            println!("{:?} => {}", sym, ctx.idents.resolve(sym.id))
        }
    }
}
