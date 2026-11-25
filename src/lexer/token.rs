use core::fmt;

use crate::interner::{IdentId, StringId};

#[derive(Debug)]
pub enum TokenKind {
    If,
    For,
    Var,
    Else,
    Enum,
    Struct,
    Func,
    NewLine,

    Assign,
    AddAssign,
    MinAssign,
    MulAssign,
    DivAssign,
    ModAssign,

    Add,
    Min,
    Mul,
    Div,
    Mod,

    Eq,
    Not,
    Gt,
    Lt,
    GtEq,
    LtEq,
    NotEq,

    Number,
    Char,
    Ident(IdentId),
    Str(StringId),
}

#[derive(Debug)]
pub struct Token {
    pub kind: TokenKind,
    pub begin: usize,
    pub end: usize,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:3} .. {:3} | {:?}", self.begin, self.end, self.kind)
    }
}
