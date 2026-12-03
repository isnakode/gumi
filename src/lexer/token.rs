use core::fmt;

use crate::interner::{IdentId, StringId};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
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

    pub fn to_string(&self) -> String {
        match self {
            TokenKind::Namespace => todo!(),
            TokenKind::If => todo!(),
            TokenKind::For => todo!(),
            TokenKind::Var => todo!(),
            TokenKind::Else => todo!(),
            TokenKind::Enum => todo!(),
            TokenKind::Struct => todo!(),
            TokenKind::Func => todo!(),
            TokenKind::Const => todo!(),
            TokenKind::Alias => todo!(),
            TokenKind::Assign => todo!(),
            TokenKind::AddAssign => todo!(),
            TokenKind::MinAssign => todo!(),
            TokenKind::MulAssign => todo!(),
            TokenKind::DivAssign => todo!(),
            TokenKind::ModAssign => todo!(),
            TokenKind::LParent => todo!(),
            TokenKind::RParent => todo!(),
            TokenKind::LBrace => todo!(),
            TokenKind::RBrace => todo!(),
            TokenKind::LSquare => todo!(),
            TokenKind::RSquare => todo!(),
            TokenKind::LAngle => todo!(),
            TokenKind::RAngle => todo!(),
            TokenKind::Colon => todo!(),
            TokenKind::SemiColon => todo!(),
            TokenKind::Dot => todo!(),
            TokenKind::Comma => todo!(),
            TokenKind::Hat => todo!(),
            TokenKind::Add => todo!(),
            TokenKind::Min => todo!(),
            TokenKind::Mul => todo!(),
            TokenKind::Div => todo!(),
            TokenKind::Mod => todo!(),
            TokenKind::And => todo!(),
            TokenKind::Ref => todo!(),
            TokenKind::Eq => todo!(),
            TokenKind::Not => todo!(),
            TokenKind::Gt => todo!(),
            TokenKind::Lt => todo!(),
            TokenKind::GtEq => todo!(),
            TokenKind::LtEq => todo!(),
            TokenKind::NotEq => todo!(),
            TokenKind::Number => todo!(),
            TokenKind::Bool(_) => todo!(),
            TokenKind::Char => todo!(),
            TokenKind::Ident(ident_id) => todo!(),
            TokenKind::String(string_id) => todo!(),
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
