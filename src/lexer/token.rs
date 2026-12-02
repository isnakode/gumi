use core::fmt;

use crate::interner::{IdentId, StringId};

#[derive(Debug, PartialEq, Eq)]
pub enum TokenKind {
    Namespace,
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
    Dot,
    Comma,
    Hat,

    Add,
    Min,
    Mul,
    Div,
    Mod,

    And,
    Ref,
    Eq,
    Not,
    Gt,
    Lt,
    GtEq,
    LtEq,
    NotEq,

    Number,
    Bool(bool),
    Char,
    Ident(IdentId),
    String(StringId),
}

impl TokenKind {
    pub fn is_stmt_starter(&self) -> bool {
        match self {
            Self::Const | Self::Func | Self::Alias | Self::Namespace => true,
            _ => todo!(),
        }
    }

    pub fn is_expr_starter(&self) -> bool {
        match self {
            Self::Ident(_) | Self::String(_) | Self::Bool(_) | Self::Number | Self::Char => true,
            _ => todo!(),
        }
    }

    pub fn is_assignment(&self) -> bool {
        match self {
            Self::Assign
            | Self::AddAssign
            | Self::MinAssign
            | Self::ModAssign
            | Self::MulAssign
            | Self::DivAssign => true,
            _ => todo!(),
        }
    }
    pub fn is_operator(&self) -> bool {
        match self {
            Self::Mul | Self::Add | Self::Min | Self::Mod | Self::Div => true,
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
