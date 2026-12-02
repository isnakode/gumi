use crate::{context::Context, lexer::token::Token};

mod lex_char;
mod lex_ident;
mod lex_number;
mod lex_operator;
mod lex_string;
pub mod token;
mod utility;

pub struct Lexer<'ctx, 'src> {
    index: usize,
    ctx: &'ctx mut Context<'src>,
    tokens: Vec<Token>,
}

impl<'ctx, 'src> Lexer<'ctx, 'src> {
    pub fn new(ctx: &'ctx mut Context<'src>) -> Self {
        Self {
            index: 0,
            ctx,
            tokens: Vec::new(),
        }
    }

    pub fn tokenize(mut self) -> Vec<Token> {
        while let Some(&c) = self.peak() {
            if c.is_ascii_alphabetic() || c == b'_' {
                self.lex_ident();
            } else if c.is_ascii_digit() {
                self.lex_number();
            } else if c == b'"' {
                let valid = self.lex_string();
                if !valid {
                    break;
                }
            } else if c == b'\'' {
                let valid = self.lex_char();
                if !valid {
                    break;
                }
            } else if c == b' ' {
                self.bump();
            } else {
                self.lex_operator();
            }
        }

        self.tokens
    }
}

#[test]
fn test_lexer() {
    let code = include_str!("../test/testdata/awal.aru");

    let mut ctx = Context::new(code);
    let lexer = Lexer::new(&mut ctx);
    let tokens = lexer.tokenize();
    for token in &tokens {
        println!("{}", token)
    }
}
