use crate::{context::Context, lexer::Lexer, parser::Parser};

mod context;
mod interner;
mod lexer;
mod parser;

fn main() {
    let code = r#"
    // contoh variable var
    pasti nama = "isnaini";

    kerjaan mulai(){
    
    }
    "#;
    let mut ctx = Context::new(code);

    let lexer = Lexer::new(&mut ctx);
    let tokens = lexer.tokenize();
    for token in &tokens {
        println!("{}", token)
    }

    let mut collector = Parser::new(&mut ctx, &tokens);
    let (scopes, symbols) = collector.collect();

    for scope in &symbols {
        println!("{:?}", scope)
    }
}
