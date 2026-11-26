use core::fmt;

use crate::interner::{IdentId, StringId};

#[derive(Debug, PartialEq, Eq)]
pub enum TokenKind {
    If,
    For,
    Var,
    Else,
    Enum,
    Struct,
    Func,
    Const,
    Alias,

    Assign,
    AddAssign,
    MinAssign,
    MulAssign,
    DivAssign,
    ModAssign,

    LParent,
    RParent,
    LBrace,
    RBrace,
    LSquare,
    RSquare,
    LAngle,
    RAngle,
    Colon,
    SemiColon,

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

impl TokenKind {
    pub fn is_stmt_starter(&self) -> bool {
        match self {
            TokenKind::Const | TokenKind::Func | TokenKind::Alias => true,
            _ => todo!(),
        }
    }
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
