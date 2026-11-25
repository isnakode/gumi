use crate::{context::Context, lexer::Lexer};

mod context;
mod interner;
mod lexer;

fn main() {
    let code = r#"
    isi nama = "isnaini"
    "#;
    let mut ctx = Context::new(code);

    let lexer = Lexer::new(&mut ctx);
    let tokens = lexer.tokenize();
    for token in tokens {
        println!("{}", token)
    }
}
